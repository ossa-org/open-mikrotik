//! Routers that are read again and again, behind ports.

mod error;
mod ports;
mod routers;
#[cfg(feature = "testing")]
pub mod testing;

pub use error::RouterError;
pub use ports::{ClockPort, Found, Ports, Reading, RouterPort, StorePort};
pub use routers::{Routers, State};
