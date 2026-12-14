//! Routers asked over HTTP on the LAN, and the documents.

mod discovery;
mod network;
mod page;
mod picture;
mod router;
mod store;

pub use router::HttpRouters;
pub use store::{DocumentStore, MODEL};

/// The clock of the machine.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl open_mikrotik_app::ClockPort for SystemClock {
    fn now(&self) -> i64 {
        let since = std::time::UNIX_EPOCH.elapsed().unwrap_or_default();
        i64::try_from(since.as_secs()).unwrap_or(i64::MAX)
    }
}
