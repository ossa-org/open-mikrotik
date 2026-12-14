//! A router read over HTTP, the way it is read in a home.

use open_mikrotik_app::{RouterError, RouterPort};
use open_mikrotik_domain::Period;
use open_mikrotik_infrastructure::HttpRouters;
use open_mikrotik_pretend::{INTERFACES, Mood, PretendRouter, series};

fn is_close(read: f64, real: f64, tolerance: f64) -> bool {
    (read - real).abs() <= tolerance * real.max(1.0)
}

#[tokio::test]
async fn a_router_tells_its_load_and_its_ports() {
    let router = PretendRouter::start().await.expect("router");
    let routers = HttpRouters::new().expect("client");
    let interfaces = routers.meet(router.address()).await.expect("meet");
    let names: Vec<_> = interfaces.iter().map(|one| one.name.as_str()).collect();
    assert_eq!(names, INTERFACES);

    let reading = routers.read(router.address()).await.expect("read");
    assert_eq!(reading.health.processor, Some(4.0));
    let memory = reading.health.memory.expect("memory");
    assert_eq!((memory.size, memory.used), (1_073_741_824.0, 38.0));
    assert_eq!(reading.health.disk.expect("disk").used, 25.5);
    let of = |name: &str| {
        let found = reading.interfaces.iter().find(|one| one.0.name == name);
        found.expect("interface").1
    };
    assert!(of("ether1").down > 0.0);
    assert_eq!(of("ether2").down, 0.0);
}

#[tokio::test]
async fn every_graph_is_read_from_its_picture() {
    let router = PretendRouter::start().await.expect("router");
    let routers = HttpRouters::new().expect("client");
    for (step, period) in Period::ALL.into_iter().enumerate() {
        let graph = routers.graph(router.address(), "ether1", period).await;
        let graph = graph.expect("graph");
        let real = series("ether1", step);
        let real = &real.down[real.down.len() - period.columns()..];
        assert_eq!(graph.down.len(), real.len());
        let most = real.iter().copied().fold(0.0, f64::max);
        assert!(is_close(graph.most().down, most, 0.01), "{period:?}");
        let total = real.iter().sum::<f64>() * f64::from(period.step()) / 8.0;
        let read = graph.total().down;
        assert!(is_close(read, total, 0.03), "{period:?}: {read} {total}");
    }
}

#[tokio::test]
async fn a_router_says_why_it_cannot_be_read() {
    let router = PretendRouter::start().await.expect("router");
    let routers = HttpRouters::new().expect("client");
    for (mood, expected) in [
        (Mood::Closed, RouterError::Closed),
        (Mood::Stranger, RouterError::Stranger),
    ] {
        router.feel(mood);
        assert_eq!(routers.meet(router.address()).await, Err(expected));
    }
    router.feel(Mood::Confused);
    let read = routers.read(router.address()).await;
    assert_eq!(read, Err(RouterError::Nonsense));
    let graph = routers.graph(router.address(), "ether1", Period::Day).await;
    assert_eq!(graph, Err(RouterError::Nonsense));
    let address = router.address();
    drop(router);
    tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    let gone = routers.meet(address).await;
    assert_eq!(gone, Err(RouterError::Unreachable));
}

#[tokio::test]
async fn an_interface_that_is_not_there_has_no_graph() {
    let router = PretendRouter::start().await.expect("router");
    let routers = HttpRouters::new().expect("client");
    let graph = routers.graph(router.address(), "ether9", Period::Day).await;
    assert_eq!(graph, Err(RouterError::Closed));
}
