//! Only the made-up router, on the port it is given. The test of the whole path adds it.
#![allow(clippy::print_stdout)]

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let router = open_mikrotik_pretend::PretendRouter::start().await?;
    println!("{}", router.address());
    std::future::pending::<()>().await;
    Ok(())
}
