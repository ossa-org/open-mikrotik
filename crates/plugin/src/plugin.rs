use std::collections::BTreeMap;
use std::sync::Arc;

use async_trait::async_trait;
use open_home_plugin::protocol::{Act, Failure, FailureCode, Thing};
use open_home_plugin::{App, Home};
use open_mikrotik_app::{RouterError, Routers, State};
use serde_json::Value;
use tokio::sync::broadcast::error::RecvError;

use crate::thing::describe;

/// The routers, and what the portal was told about them last.
#[derive(Debug)]
pub struct MikroTikPlugin {
    routers: Arc<Routers>,
}

impl MikroTikPlugin {
    /// Shows every router to the portal and keeps it up to date from here on.
    pub fn start(home: Home, routers: Arc<Routers>) -> Arc<Self> {
        tokio::spawn(keep_telling(home, routers.clone()));
        Arc::new(Self { routers })
    }

    pub fn routers(&self) -> &Arc<Routers> {
        &self.routers
    }
}

/// The failure in the words of the portal.
pub fn failure(error: &RouterError) -> Failure {
    let code = match error {
        RouterError::Domain(_) | RouterError::AlreadyHere => FailureCode::Invalid,
        RouterError::NotFound => FailureCode::NotFound,
        RouterError::Unreachable | RouterError::Closed | RouterError::Stranger => {
            FailureCode::Unavailable
        }
        RouterError::Nonsense | RouterError::Store(_) => FailureCode::Failed,
    };
    Failure::new(code, error.to_string())
}

#[derive(Default)]
struct Told {
    things: BTreeMap<String, Thing>,
    measures: BTreeMap<&'static str, usize>,
}

/// Tells only what is different.
async fn keep_telling(home: Home, routers: Arc<Routers>) {
    let mut changes = routers.changes();
    let mut told = Told::default();
    loop {
        if let Err(error) = tell(&home, &routers.states(), &mut told).await {
            tracing::warn!(%error, "the home was not told");
            return;
        }
        if changes.recv().await == Err(RecvError::Closed) {
            return;
        }
        while changes.try_recv().is_ok() {}
    }
}

async fn tell(home: &Home, states: &[State], told: &mut Told) -> Result<(), Failure> {
    let things: BTreeMap<_, _> = states
        .iter()
        .map(describe)
        .map(|thing| (thing.id.clone(), thing))
        .collect();
    for (id, thing) in &things {
        if told.things.get(id) != Some(thing) {
            home.put(thing).await?;
        }
    }
    for id in told.things.keys().filter(|id| !things.contains_key(*id)) {
        home.remove(id).await?;
    }
    told.things = things;
    let silent = states.iter().filter(|state| state.trouble.is_some());
    for (name, count) in [
        ("routers", states.len()),
        ("routers_silent", silent.count()),
    ] {
        if told.measures.insert(name, count) != Some(count) {
            let count = u32::try_from(count).unwrap_or(u32::MAX);
            home.measure(name, count.into()).await?;
        }
    }
    Ok(())
}

#[async_trait]
impl App for MikroTikPlugin {
    async fn act(&self, _: Act) -> Result<Value, Failure> {
        Err(Failure::new(
            FailureCode::NotFound,
            "this plugin only reads a router",
        ))
    }

    /// The routers came from a backup, so all of them are read again.
    async fn reload(&self) {
        if let Err(error) = self.routers.reload().await {
            tracing::warn!(%error, "the routers were not read again");
            return;
        }
        self.routers.read_what_is_due().await;
    }

    async fn stop(&self) {
        self.routers.stop();
    }
}
