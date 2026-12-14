//! The whole plugin in a browser, with a made-up router and no portal.
//!
//! `cargo run -p open-mikrotik-plugin --example workbench` and open the address it prints. With
//! `empty` at the end there is no router yet, the way a person sees it first. The search for
//! routers is a real one.
#![allow(clippy::print_stdout)]

#[cfg(unix)]
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    use std::path::Path;
    use std::sync::Arc;

    use open_home_plugin::protocol::Caller;
    use open_home_plugin::testing::FakeHome;
    use open_home_plugin::view::axum;
    use open_home_plugin::view::axum::extract::Request;
    use open_home_plugin::view::axum::http::HeaderValue;
    use open_home_plugin::view::axum::middleware::{Next, from_fn};
    use open_mikrotik_app::{Ports, Routers};
    use open_mikrotik_infrastructure::{DocumentStore, HttpRouters, MODEL, SystemClock};
    use open_mikrotik_plugin::{MikroTikPlugin, view};
    use open_mikrotik_pretend::PretendRouter;

    const ADDRESS: &str = "127.0.0.1:1460";
    const PERSON: &str = r#"{"person":"Ala","all":"manage"}"#;

    let (_portal, home) = FakeHome::start(MODEL.app).await?;
    let router = PretendRouter::start().await?;
    let routers = Routers::start(Ports {
        routers: Arc::new(HttpRouters::new()?),
        store: Arc::new(DocumentStore::new(home.documents(MODEL).await?)),
        clock: Arc::new(SystemClock),
    });
    let routers = routers.await?;
    if std::env::args().nth(1).as_deref() != Some("empty") {
        routers.add(router.address(), "Router").await?;
    }
    let plugin = MikroTikPlugin::start(home.clone(), routers);
    home.attach(plugin.clone());
    let as_manager = from_fn(|mut request: Request, next: Next| async {
        let person = HeaderValue::from_static(PERSON);
        request.headers_mut().insert(Caller::HEADER, person);
        next.run(request).await
    });
    let view = view(plugin, Path::new("web")).layer(as_manager);
    let listener = tokio::net::TcpListener::bind(ADDRESS).await?;
    println!("http://{ADDRESS}, with a router at {}", router.address());
    axum::serve(listener, view).await?;
    Ok(())
}

#[cfg(not(unix))]
fn main() {}
