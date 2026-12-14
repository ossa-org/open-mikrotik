use std::net::SocketAddrV4;
use std::sync::Arc;

use async_trait::async_trait;
use open_mikrotik_domain::{Graph, Health, Interface, Period, Router, RouterId, Traffic};

use crate::RouterError;

/// A router in the home, and whether it shows its graphs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Found {
    pub address: SocketAddrV4,
    pub is_open: bool,
}

/// What a router says about itself and its interfaces at one moment.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Reading {
    pub health: Health,
    pub interfaces: Vec<(Interface, Traffic)>,
}

/// The graphs that a router shows without an account.
#[async_trait]
pub trait RouterPort: Send + Sync {
    /// Looks for routers in the networks of the home.
    async fn look_around(&self) -> Vec<Found>;
    /// The interfaces that the router keeps graphs of.
    async fn meet(&self, address: SocketAddrV4) -> Result<Vec<Interface>, RouterError>;
    async fn read(&self, address: SocketAddrV4) -> Result<Reading, RouterError>;
    /// `path` is the one of the interface.
    async fn graph(
        &self,
        address: SocketAddrV4,
        path: &str,
        period: Period,
    ) -> Result<Graph, RouterError>;
}

#[async_trait]
pub trait StorePort: Send + Sync {
    async fn routers(&self) -> Result<Vec<Router>, RouterError>;
    async fn keep(&self, router: &Router) -> Result<(), RouterError>;
    async fn forget(&self, id: &RouterId) -> Result<(), RouterError>;
}

pub trait ClockPort: Send + Sync {
    /// Seconds since 1970.
    fn now(&self) -> i64;
}

#[derive(Clone)]
pub struct Ports {
    pub routers: Arc<dyn RouterPort>,
    pub store: Arc<dyn StorePort>,
    pub clock: Arc<dyn ClockPort>,
}

impl std::fmt::Debug for Ports {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Ports").finish_non_exhaustive()
    }
}
