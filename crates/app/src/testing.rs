//! Ports that live in memory, for tests.

use std::collections::BTreeMap;
use std::net::{Ipv4Addr, SocketAddrV4};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use open_mikrotik_domain::{
    Graph, Health, Interface, Part, Period, Router, RouterId, Summary, Traffic,
};

use crate::{ClockPort, Found, Ports, Reading, RouterError, RouterPort, StorePort};

/// Where the only router of a [`FakeRouters`] is.
pub const ADDRESS: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::new(192, 168, 88, 1), 80);

#[derive(Debug, Default)]
struct Inside {
    now: i64,
    asked: usize,
    failure: Option<RouterError>,
    kept: BTreeMap<RouterId, Router>,
}

/// One router with two ports, a store and a clock that only moves when told to.
#[derive(Debug, Default)]
pub struct FakeRouters(Mutex<Inside>);

impl FakeRouters {
    pub fn ports(self: &Arc<Self>) -> Ports {
        Ports {
            routers: self.clone(),
            store: self.clone(),
            clock: self.clone(),
        }
    }

    pub fn wait(&self, seconds: i64) {
        self.0.lock().expect("inside").now += seconds;
    }

    /// From now on every question to the router ends like this.
    pub fn fail(&self, failure: Option<RouterError>) {
        self.0.lock().expect("inside").failure = failure;
    }

    /// How many questions the router got.
    pub fn asked(&self) -> usize {
        self.0.lock().expect("inside").asked
    }

    fn answer<T>(&self, answer: T) -> Result<T, RouterError> {
        let mut inside = self.0.lock().expect("inside");
        inside.asked += 1;
        inside.failure.clone().map_or(Ok(answer), Err)
    }
}

pub fn interface(name: &str) -> Interface {
    Interface {
        name: name.to_owned(),
        path: name.to_owned(),
    }
}

/// What the router says: some traffic to the internet, and a quiet second port.
pub fn reading() -> Reading {
    let traffic = Traffic {
        down: 600_000.0,
        up: 500_000.0,
    };
    Reading {
        health: Health {
            processor: Some(1.0),
            memory: Some(Part {
                size: 268_435_456.0,
                used: 24.2,
            }),
            disk: None,
        },
        interfaces: vec![
            (interface("bridge"), Traffic::default()),
            (interface("ether1"), traffic),
            (interface("ether2"), Traffic::default()),
        ],
    }
}

#[async_trait]
impl RouterPort for FakeRouters {
    async fn look_around(&self) -> Vec<Found> {
        vec![Found {
            address: ADDRESS,
            is_open: true,
        }]
    }

    async fn meet(&self, _: SocketAddrV4) -> Result<Vec<Interface>, RouterError> {
        let interfaces = reading().interfaces.into_iter().map(|one| one.0);
        self.answer(interfaces.collect())
    }

    async fn read(&self, _: SocketAddrV4) -> Result<Reading, RouterError> {
        self.answer(reading())
    }

    async fn graph(&self, _: SocketAddrV4, _: &str, period: Period) -> Result<Graph, RouterError> {
        let of = |value| Traffic {
            down: value,
            up: value,
        };
        let summary = Summary {
            most: of(8_000_000.0),
            average: of(4_000_000.0),
            now: of(0.0),
        };
        self.answer(Graph::read(period, &[0, 100], &[0, 100], &summary))
    }
}

#[async_trait]
impl StorePort for FakeRouters {
    async fn routers(&self) -> Result<Vec<Router>, RouterError> {
        let inside = self.0.lock().expect("inside");
        Ok(inside.kept.values().cloned().collect())
    }

    async fn keep(&self, router: &Router) -> Result<(), RouterError> {
        let mut inside = self.0.lock().expect("inside");
        inside.kept.insert(router.id.clone(), router.clone());
        Ok(())
    }

    async fn forget(&self, id: &RouterId) -> Result<(), RouterError> {
        self.0.lock().expect("inside").kept.remove(id);
        Ok(())
    }
}

impl ClockPort for FakeRouters {
    fn now(&self) -> i64 {
        self.0.lock().expect("inside").now
    }
}
