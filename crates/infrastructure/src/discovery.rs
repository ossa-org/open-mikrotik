use std::collections::BTreeSet;
use std::net::{Ipv4Addr, SocketAddrV4};
use std::time::Duration;

use futures::{StreamExt, stream};
use open_mikrotik_app::Found;
use open_mikrotik_domain::is_home_address;
use tokio::net::TcpStream;
use tokio::time::timeout;

use crate::network::own_networks;
use crate::router::HttpRouters;

const PORT: u16 = 80;
const KNOCK: Duration = Duration::from_millis(400);
const AT_ONCE: usize = 128;

/// The third number of home networks. The one that MikroTik uses comes first.
const HOMES: [u8; 14] = [88, 0, 1, 2, 3, 4, 8, 10, 31, 50, 68, 86, 100, 178];

/// Looks for routers without asking anybody outside the home.
///
/// A router is nearly always the first or the last address of its network, so those are tried
/// first. Only when none is there, every neighbour is asked.
pub async fn look_around(routers: &HttpRouters) -> Vec<Found> {
    let near = own_networks();
    let own = near.iter().map(|one| one.address().octets());
    let usual = HOMES.iter().map(|third| [192, 168, *third, 0]);
    let doors = own
        .chain(usual)
        .flat_map(|[a, b, c, _]| [1, 254].map(|last| Ipv4Addr::new(a, b, c, last)));
    let found = knock(routers, doors).await;
    if !found.is_empty() {
        return found;
    }
    knock(routers, near.iter().flat_map(|one| one.scan_targets())).await
}

async fn knock(routers: &HttpRouters, addresses: impl Iterator<Item = Ipv4Addr>) -> Vec<Found> {
    let targets: BTreeSet<_> = addresses
        .filter(|address| is_home_address(*address))
        .map(|address| SocketAddrV4::new(address, PORT))
        .collect();
    greet(routers, targets).await
}

async fn greet(routers: &HttpRouters, targets: BTreeSet<SocketAddrV4>) -> Vec<Found> {
    let mut found: Vec<_> = stream::iter(targets)
        .map(|target| async move {
            let door = timeout(KNOCK, TcpStream::connect(target)).await;
            door.ok()?.ok()?;
            routers.greet(target).await
        })
        .buffer_unordered(AT_ONCE)
        .filter_map(|found| async move { found })
        .collect()
        .await;
    found.sort_by_key(|one| (!one.is_open, one.address));
    found
}

#[cfg(test)]
mod tests {
    use open_mikrotik_pretend::{Mood, PretendRouter};

    use super::*;

    #[tokio::test]
    async fn only_routers_are_found_and_the_open_ones_first() {
        let closed = PretendRouter::start().await.expect("router");
        closed.feel(Mood::Closed);
        let open = PretendRouter::start().await.expect("router");
        let printer = PretendRouter::start().await.expect("printer");
        printer.feel(Mood::Stranger);
        let all = [closed.address(), open.address(), printer.address()];
        let routers = HttpRouters::new().expect("client");
        let found = greet(&routers, all.into()).await;
        let expected = [(open.address(), true), (closed.address(), false)];
        assert_eq!(
            found,
            expected.map(|(address, is_open)| Found { address, is_open })
        );
    }
}
