use std::net::Ipv4Addr;

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DomainError {
    #[error("the router needs a name of at most 60 characters")]
    Name,
    #[error("this is not an address in a home network")]
    NotAtHome,
    #[error("the router has no such interface")]
    NoInterface,
    #[error("prefix length {0} is not a valid IPv4 prefix")]
    InvalidPrefixLength(u8),
    #[error("netmask {0} is not a contiguous IPv4 netmask")]
    InvalidNetmask(Ipv4Addr),
}
