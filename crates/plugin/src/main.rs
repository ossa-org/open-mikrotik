#[cfg(unix)]
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    open_home_plugin::start_log();
    open_mikrotik_plugin::run(std::path::Path::new("web")).await
}

#[cfg(not(unix))]
fn main() {}
