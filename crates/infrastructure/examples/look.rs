//! Looks for routers in the home and reads the first one once, without changing anything.
//!
//! `cargo run -p open-mikrotik-infrastructure --example look`
#![allow(clippy::print_stdout)]

use open_mikrotik_app::RouterPort;
use open_mikrotik_domain::{Period, guess_internet};
use open_mikrotik_infrastructure::HttpRouters;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let routers = HttpRouters::new()?;
    let found = routers.look_around().await;
    println!("{} found", found.len());
    let Some(open) = found.iter().find(|one| one.is_open) else {
        return Ok(());
    };
    let reading = routers.read(open.address).await?;
    println!(
        "{:?}, {} interfaces",
        reading.health,
        reading.interfaces.len()
    );
    let interfaces: Vec<_> = reading.interfaces.into_iter().map(|one| one.0).collect();
    let internet = guess_internet(&interfaces).ok_or("no interface")?;
    for period in Period::ALL {
        let graph = routers.graph(open.address, &internet.path, period).await?;
        println!(
            "{} {}: {} columns, at most {:.1} Mb/s, {:.1} GB",
            internet.name,
            period.name(),
            graph.down.len(),
            graph.most().down / 1e6,
            graph.total().down / 1e9
        );
    }
    Ok(())
}
