//! Open MikroTik as a plugin of Open Home.
//!
//! Every router is a thing of the home. The page of the plugin adds routers and shows their
//! traffic.
#![cfg(unix)]

mod plugin;
mod show;
mod thing;
mod view;

use std::path::Path;
use std::sync::Arc;

use open_home_plugin::{Home, Settings};
use open_mikrotik_app::{Ports, Routers};
use open_mikrotik_infrastructure::{DocumentStore, HttpRouters, MODEL, SystemClock};

pub use plugin::MikroTikPlugin;
pub use view::view;

/// Connects to the portal and serves until it says to stop. `web` is the folder of the page.
pub async fn run(web: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let settings = Settings::from_env()?;
    let home = Home::connect(&settings, MODEL.version).await?;
    let store = DocumentStore::new(home.documents(MODEL).await?);
    let routers = Routers::start(Ports {
        routers: Arc::new(HttpRouters::new()?),
        store: Arc::new(store),
        clock: Arc::new(SystemClock),
    });
    let plugin = MikroTikPlugin::start(home.clone(), routers.await?);
    let view = view(plugin.clone(), web);
    Ok(home.serve(&settings, plugin, view).await?)
}
