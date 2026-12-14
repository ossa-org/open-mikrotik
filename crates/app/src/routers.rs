use std::collections::BTreeMap;
use std::net::SocketAddrV4;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use open_mikrotik_domain::{
    DomainError, Graph, Interface, Period, Router, RouterId, Traffic, guess_internet,
};
use tokio::sync::broadcast;
use tokio::task::JoinHandle;

use crate::{Found, Ports, Reading, RouterError};

const MINUTE: i64 = 60;
const LOOK: Duration = Duration::from_secs(15);
const AGAIN: i64 = MINUTE / 2;
const SHOWN_FOR: i64 = 15 * MINUTE;
const WAITING: usize = 16;

/// How often something is read. A router writes new numbers every five minutes.
const fn pace(period: Period) -> i64 {
    match period {
        Period::Day => 2 * MINUTE,
        Period::Week | Period::Month | Period::Year => 30 * MINUTE,
    }
}

/// A router with what it said last, and `at` when that was.
#[derive(Debug, Clone, PartialEq)]
pub struct State {
    pub router: Router,
    pub reading: Option<Reading>,
    pub graphs: BTreeMap<Period, Graph>,
    pub at: Option<i64>,
    pub trouble: Option<RouterError>,
    due: BTreeMap<Period, i64>,
}

impl State {
    fn new(router: Router) -> Self {
        Self {
            router,
            reading: None,
            graphs: BTreeMap::new(),
            at: None,
            trouble: None,
            due: BTreeMap::new(),
        }
    }

    /// The traffic to the internet, as an average of the last five minutes.
    pub fn internet(&self) -> Option<Traffic> {
        let interfaces = &self.reading.as_ref()?.interfaces;
        let is_internet = |one: &&(Interface, Traffic)| one.0.path == self.router.internet;
        Some(interfaces.iter().find(is_internet)?.1)
    }

    /// The interface to the internet and then the sockets of the box.
    pub fn ports(&self) -> Vec<&(Interface, Traffic)> {
        let interfaces = self.reading.as_ref().map(|reading| &reading.interfaces);
        let is_internet = |one: &&(Interface, Traffic)| one.0.path == self.router.internet;
        let all = || interfaces.into_iter().flatten();
        all()
            .filter(is_internet)
            .chain(all().filter(|one| one.0.is_port() && !is_internet(one)))
            .collect()
    }
}

/// The routers of a home. It reads them on its own and tells who listens.
pub struct Routers {
    ports: Ports,
    states: Mutex<BTreeMap<RouterId, State>>,
    changes: broadcast::Sender<()>,
    reading: Mutex<Option<JoinHandle<()>>>,
}

impl std::fmt::Debug for Routers {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Routers").finish_non_exhaustive()
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Routers {
    /// Takes the routers that were kept and starts to read them.
    pub async fn start(ports: Ports) -> Result<Arc<Self>, RouterError> {
        let routers = Arc::new(Self {
            ports,
            states: Mutex::default(),
            changes: broadcast::channel(WAITING).0,
            reading: Mutex::default(),
        });
        routers.reload().await?;
        let reading = tokio::spawn({
            let routers = Arc::downgrade(&routers);
            async move {
                while let Some(routers) = routers.upgrade() {
                    routers.read_what_is_due().await;
                    drop(routers);
                    tokio::time::sleep(LOOK).await;
                }
            }
        });
        *lock(&routers.reading) = Some(reading);
        Ok(routers)
    }

    pub fn stop(&self) {
        if let Some(reading) = lock(&self.reading).take() {
            reading.abort();
        }
    }

    /// The routers came from somewhere else, so all of them are read again.
    pub async fn reload(&self) -> Result<(), RouterError> {
        let kept = self.ports.store.routers().await?;
        let states = kept
            .into_iter()
            .map(|one| (one.id.clone(), State::new(one)));
        *lock(&self.states) = states.collect();
        self.tell();
        Ok(())
    }

    /// Hears `()` after every change.
    pub fn changes(&self) -> broadcast::Receiver<()> {
        self.changes.subscribe()
    }

    fn tell(&self) {
        let _ = self.changes.send(());
    }

    pub fn states(&self) -> Vec<State> {
        lock(&self.states).values().cloned().collect()
    }

    fn router(&self, id: &RouterId) -> Result<Router, RouterError> {
        let states = lock(&self.states);
        let state = states.get(id).ok_or(RouterError::NotFound)?;
        Ok(state.router.clone())
    }

    /// Routers in the home that were not added yet.
    pub async fn look_around(&self) -> Vec<Found> {
        let mut found = self.ports.routers.look_around().await;
        let states = lock(&self.states);
        found.retain(|one| {
            !states
                .values()
                .any(|state| state.router.address == one.address)
        });
        found
    }

    /// Adds a router with a guess which interface leads to the internet, and reads it at once.
    pub async fn add(&self, address: SocketAddrV4, name: &str) -> Result<RouterId, RouterError> {
        let is_here = |state: &State| state.router.address == address;
        if lock(&self.states).values().any(is_here) {
            return Err(RouterError::AlreadyHere);
        }
        let interfaces = self.ports.routers.meet(address).await?;
        let internet = guess_internet(&interfaces).ok_or(RouterError::Closed)?;
        let mut router = Router {
            id: RouterId::next(lock(&self.states).keys()),
            name: String::new(),
            address,
            internet: internet.path.clone(),
        };
        router.rename(name)?;
        self.ports.store.keep(&router).await?;
        let id = router.id.clone();
        lock(&self.states).insert(id.clone(), State::new(router));
        self.read_what_is_due().await;
        self.tell();
        Ok(id)
    }

    pub async fn rename(&self, id: &RouterId, name: &str) -> Result<(), RouterError> {
        let mut router = self.router(id)?;
        router.rename(name)?;
        self.keep(router, false).await
    }

    /// Says which interface leads to the internet.
    pub async fn choose(&self, id: &RouterId, path: &str) -> Result<(), RouterError> {
        let mut router = self.router(id)?;
        let interfaces = self.ports.routers.meet(router.address).await?;
        let chosen = interfaces.into_iter().find(|one| one.path == path);
        router.internet = chosen.ok_or(DomainError::NoInterface)?.path;
        self.keep(router, true).await?;
        self.read_what_is_due().await;
        self.tell();
        Ok(())
    }

    async fn keep(&self, router: Router, starts_over: bool) -> Result<(), RouterError> {
        self.ports.store.keep(&router).await?;
        if let Some(state) = lock(&self.states).get_mut(&router.id) {
            state.router = router;
            if starts_over {
                state.graphs.clear();
                state.due.clear();
            }
        }
        self.tell();
        Ok(())
    }

    pub async fn forget(&self, id: &RouterId) -> Result<(), RouterError> {
        self.router(id)?;
        self.ports.store.forget(id).await?;
        lock(&self.states).remove(id);
        self.tell();
        Ok(())
    }

    /// Reads every router whose time has come. One router is asked for one thing at a time.
    pub async fn read_what_is_due(&self) {
        let now = self.ports.clock.now();
        let mut due = Vec::new();
        for state in lock(&self.states).values_mut() {
            let is_due = |period: &Period| state.due.get(period).is_none_or(|at| *at <= now);
            let periods: Vec<_> = Period::ALL.into_iter().filter(is_due).collect();
            for period in &periods {
                state.due.insert(*period, now + AGAIN);
            }
            if !periods.is_empty() {
                due.push((state.router.clone(), periods));
            }
        }
        if due.is_empty() {
            return;
        }
        let reading = due
            .iter()
            .map(|(router, periods)| self.read(router, periods, now));
        futures::future::join_all(reading).await;
        self.tell();
    }

    async fn read(&self, router: &Router, periods: &[Period], now: i64) {
        for period in periods {
            let graph = self
                .ports
                .routers
                .graph(router.address, &router.internet, *period);
            let mut answer = graph.await.map(|graph| (graph, None));
            if let (Period::Day, Ok((_, reading))) = (period, &mut answer) {
                match self.ports.routers.read(router.address).await {
                    Ok(read) => *reading = Some(read),
                    Err(error) => answer = Err(error),
                }
            }
            let has_failed = answer.is_err();
            self.take(router, *period, answer, now);
            if has_failed {
                return;
            }
        }
    }

    /// Writes an answer down, unless another interface was chosen in the meantime.
    fn take(
        &self,
        router: &Router,
        period: Period,
        answer: Result<(Graph, Option<Reading>), RouterError>,
        now: i64,
    ) {
        let mut states = lock(&self.states);
        let Some(state) = states.get_mut(&router.id) else {
            return;
        };
        if state.router.internet != router.internet {
            return;
        }
        match answer {
            Ok((graph, reading)) => {
                state.graphs.insert(period, graph);
                state.reading = reading.or(state.reading.take());
                state.trouble = None;
                state.at = Some(now);
                state.due.insert(period, now + pace(period));
            }
            Err(error) => {
                tracing::warn!(router = router.id.as_str(), %error, "no new answer");
                state.trouble = Some(error);
                if state.at.is_none_or(|at| now - at > SHOWN_FOR) {
                    state.reading = None;
                    state.graphs.clear();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{ADDRESS, FakeRouters};

    async fn start() -> (Arc<FakeRouters>, Arc<Routers>) {
        let fake = Arc::new(FakeRouters::default());
        let routers = Routers::start(fake.ports()).await.expect("start");
        (fake, routers)
    }

    #[tokio::test]
    async fn a_router_is_added_once_and_read_at_once() {
        let (_, routers) = start().await;
        assert_eq!(routers.look_around().await.len(), 1);
        let id = routers.add(ADDRESS, "Router").await.expect("add");
        assert!(routers.look_around().await.is_empty());
        let state = routers.states().swap_remove(0);
        assert_eq!(state.router.internet, "ether1");
        assert_eq!(state.internet().expect("traffic").down, 600_000.0);
        assert_eq!(state.graphs.len(), 4);
        let ports: Vec<_> = state
            .ports()
            .iter()
            .map(|one| one.0.name.as_str())
            .collect();
        assert_eq!(ports, ["ether1", "ether2"]);
        let again = routers.add(ADDRESS, "Router").await;
        assert_eq!(again, Err(RouterError::AlreadyHere));
        routers.forget(&id).await.expect("forget");
        assert!(routers.states().is_empty());
        assert_eq!(routers.forget(&id).await, Err(RouterError::NotFound));
    }

    #[tokio::test]
    async fn another_interface_leads_to_the_internet() {
        let (_, routers) = start().await;
        let id = routers.add(ADDRESS, "Router").await.expect("add");
        routers.choose(&id, "ether2").await.expect("choose");
        let state = routers.states().swap_remove(0);
        assert_eq!(state.internet().expect("traffic").down, 0.0);
        assert_eq!(state.ports()[0].0.name, "ether2");
        let wrong = routers.choose(&id, "ether9").await;
        assert_eq!(wrong, Err(DomainError::NoInterface.into()));
        routers.rename(&id, "Attic").await.expect("rename");
        assert_eq!(routers.states()[0].router.name, "Attic");
        assert!(routers.rename(&id, "").await.is_err());
    }

    #[tokio::test]
    async fn a_silent_router_keeps_its_numbers_for_a_while() {
        let (fake, routers) = start().await;
        routers.add(ADDRESS, "Router").await.expect("add");
        let asked = fake.asked();
        fake.wait(MINUTE);
        routers.read_what_is_due().await;
        assert_eq!(fake.asked(), asked);

        fake.fail(Some(RouterError::Unreachable));
        fake.wait(2 * MINUTE);
        routers.read_what_is_due().await;
        let state = routers.states().swap_remove(0);
        assert_eq!(state.trouble, Some(RouterError::Unreachable));
        assert!(state.reading.is_some());

        fake.wait(SHOWN_FOR);
        routers.read_what_is_due().await;
        let state = routers.states().swap_remove(0);
        assert!(state.reading.is_none() && state.graphs.is_empty());

        fake.fail(None);
        fake.wait(MINUTE);
        routers.read_what_is_due().await;
        let state = routers.states().swap_remove(0);
        assert!(state.trouble.is_none() && state.reading.is_some());
    }

    #[tokio::test]
    async fn a_router_without_graphs_is_not_added() {
        let (fake, routers) = start().await;
        fake.fail(Some(RouterError::Closed));
        let added = routers.add(ADDRESS, "Router").await;
        assert_eq!(added, Err(RouterError::Closed));
        assert!(routers.states().is_empty());
    }

    #[tokio::test]
    async fn the_routers_are_read_on_their_own_until_it_stops() {
        let (_, routers) = start().await;
        routers.add(ADDRESS, "Router").await.expect("add");
        let mut changes = routers.changes();
        routers.reload().await.expect("reload");
        changes.recv().await.expect("change");
        assert!(routers.states()[0].reading.is_none());
        routers.read_what_is_due().await;
        assert!(routers.states()[0].reading.is_some());
        routers.stop();
        assert!(format!("{routers:?}").contains("Routers"));
    }
}
