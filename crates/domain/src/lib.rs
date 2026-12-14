//! Routers, their ports, and what their graphs tell.

mod error;
mod graph;
mod network;
mod router;

pub use error::DomainError;
pub use graph::{Graph, Period, Summary, Traffic};
pub use network::{Subnet, is_home_address};
pub use router::{Health, Interface, Part, Router, RouterId, guess_internet};
