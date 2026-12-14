use std::net::SocketAddrV4;

use crate::{DomainError, is_home_address};

const LONGEST_NAME: usize = 60;

/// Interfaces that are no port on the box.
const WITHOUT_A_SOCKET: [&str; 20] = [
    "lo",
    "bridge",
    "vlan",
    "pppoe",
    "pptp",
    "l2tp",
    "sstp",
    "ovpn",
    "wireguard",
    "wg",
    "zerotier",
    "eoip",
    "gre",
    "ipip",
    "veth",
    "vrrp",
    "bond",
    "wifi",
    "wlan",
    "cap",
];

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct RouterId(String);

impl RouterId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// The first free number. A number that was used before comes back only with its router.
    pub fn next<'a>(taken: impl Iterator<Item = &'a Self>) -> Self {
        let highest = taken
            .filter_map(|id| id.0.strip_prefix("router-")?.parse::<u32>().ok())
            .max();
        Self(format!("router-{}", highest.unwrap_or(0) + 1))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// An interface that the router keeps graphs of. `path` is how its page is called.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Interface {
    pub name: String,
    pub path: String,
}

impl Interface {
    /// Whether a cable goes into it.
    pub fn is_port(&self) -> bool {
        let name = self.name.to_lowercase();
        !WITHOUT_A_SOCKET.iter().any(|one| name.starts_with(one))
    }
}

/// The interface that most likely leads to the internet. A person may choose another.
pub fn guess_internet(interfaces: &[Interface]) -> Option<&Interface> {
    let named = |is_so: fn(&str) -> bool| {
        interfaces
            .iter()
            .find(|one| is_so(&one.name.to_lowercase()))
    };
    named(|name| name.starts_with("pppoe"))
        .or_else(|| named(|name| name.contains("wan") || name.contains("internet")))
        .or_else(|| named(|name| name.starts_with("lte")))
        .or_else(|| named(|name| name == "ether1"))
        .or_else(|| interfaces.iter().find(|one| one.is_port()))
        .or_else(|| interfaces.first())
}

/// A router of the home. `internet` is the path of the interface that leads out of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Router {
    pub id: RouterId,
    pub name: String,
    pub address: SocketAddrV4,
    pub internet: String,
}

impl Router {
    pub fn rename(&mut self, name: &str) -> Result<(), DomainError> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > LONGEST_NAME {
            return Err(DomainError::Name);
        }
        name.clone_into(&mut self.name);
        Ok(())
    }

    /// Reads an address as a person types it, with a port only when it is not the usual one.
    pub fn parse_address(text: &str) -> Result<SocketAddrV4, DomainError> {
        let text = text.trim().trim_start_matches("http://");
        let text = text.split('/').next().unwrap_or_default();
        let address = text
            .parse()
            .or_else(|_| text.parse().map(|address| SocketAddrV4::new(address, 80)))
            .map_err(|_| DomainError::NotAtHome)?;
        let is_fine = is_home_address(*address.ip()) || address.ip().is_loopback();
        is_fine.then_some(address).ok_or(DomainError::NotAtHome)
    }
}

/// Memory or disk: how much there is in bytes, and the share that is used, in percent.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Part {
    pub size: f64,
    pub used: f64,
}

/// What the router says about itself. It may keep graphs of some of it only.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Health {
    pub processor: Option<f64>,
    pub memory: Option<Part>,
    pub disk: Option<Part>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn interfaces(names: &[&str]) -> Vec<Interface> {
        let interface = |name: &&str| Interface {
            name: (*name).to_owned(),
            path: (*name).to_owned(),
        };
        names.iter().map(interface).collect()
    }

    #[test]
    fn the_way_to_the_internet_is_guessed() {
        for (names, expected) in [
            (&["bridge", "ether1", "ether2", "lo"][..], "ether1"),
            (&["bridge", "ether1", "pppoe-out1"], "pppoe-out1"),
            (&["ether1", "ether5-WAN"], "ether5-WAN"),
            (&["bridge", "ether2", "lte1"], "lte1"),
            (&["bridge", "sfp-sfpplus1"], "sfp-sfpplus1"),
            (&["bridge", "lo"], "bridge"),
        ] {
            let all = interfaces(names);
            assert_eq!(guess_internet(&all).expect("guess").name, expected);
        }
        assert_eq!(guess_internet(&[]), None);
    }

    #[test]
    fn only_a_socket_is_a_port() {
        let ports: Vec<_> = interfaces(&["bridge", "ether2", "sfp1", "wlan1", "lo", "combo1"])
            .into_iter()
            .filter(Interface::is_port)
            .map(|one| one.name)
            .collect();
        assert_eq!(ports, ["ether2", "sfp1", "combo1"]);
    }

    #[test]
    fn an_address_is_read_the_way_it_is_typed() {
        for text in ["192.168.88.1", " http://192.168.88.1/graphs/ "] {
            let address = Router::parse_address(text).expect(text);
            assert_eq!(address.to_string(), "192.168.88.1:80");
        }
        let other = Router::parse_address("10.0.0.1:8080").expect("port");
        assert_eq!(other.port(), 8080);
        for text in ["8.8.8.8", "router", "", "192.168.88.1:99999"] {
            assert_eq!(Router::parse_address(text), Err(DomainError::NotAtHome));
        }
    }

    #[test]
    fn a_name_is_short_and_not_empty() {
        let mut router = Router {
            id: RouterId::next([RouterId::new("router-4"), RouterId::new("x")].iter()),
            name: "Router".to_owned(),
            address: Router::parse_address("192.168.88.1").expect("address"),
            internet: "ether1".to_owned(),
        };
        assert_eq!(router.id.as_str(), "router-5");
        router.rename("  Attic ").expect("rename");
        assert_eq!(router.name, "Attic");
        assert_eq!(router.rename(" "), Err(DomainError::Name));
        assert_eq!(router.rename(&"a".repeat(61)), Err(DomainError::Name));
    }
}
