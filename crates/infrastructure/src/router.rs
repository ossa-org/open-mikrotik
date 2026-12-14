use std::net::SocketAddrV4;
use std::time::Duration;

use async_trait::async_trait;
use futures::StreamExt;
use open_mikrotik_app::{Found, Reading, RouterError, RouterPort};
use open_mikrotik_domain::{Graph, Health, Interface, Period};
use reqwest::StatusCode;
use reqwest::redirect::Policy;

use crate::{discovery, page, picture};

const PATIENCE: Duration = Duration::from_secs(8);
const MOST_BYTES: usize = 1024 * 1024;

/// Routers that show their graphs over HTTP. They are asked without an account, and only to read.
#[derive(Debug, Clone)]
pub struct HttpRouters(reqwest::Client);

impl HttpRouters {
    /// A router never sends anybody elsewhere, so a redirect is not followed.
    pub fn new() -> Result<Self, reqwest::Error> {
        let client = reqwest::Client::builder()
            .timeout(PATIENCE)
            .redirect(Policy::none())
            .no_proxy()
            .build()?;
        Ok(Self(client))
    }

    async fn get(&self, address: SocketAddrV4, path: &str) -> Result<Vec<u8>, RouterError> {
        let request = self.0.get(format!("http://{address}/{path}"));
        let answer = request.send().await.map_err(|_| RouterError::Unreachable)?;
        match answer.status() {
            StatusCode::OK => {}
            status if status.is_server_error() => return Err(RouterError::Unreachable),
            _ => return Err(RouterError::Closed),
        }
        let mut bytes = Vec::new();
        let mut parts = answer.bytes_stream();
        while let Some(part) = parts.next().await {
            bytes.extend_from_slice(&part.map_err(|_| RouterError::Unreachable)?);
            if bytes.len() > MOST_BYTES {
                return Err(RouterError::Nonsense);
            }
        }
        Ok(bytes)
    }

    async fn page(&self, address: SocketAddrV4, path: &str) -> Result<String, RouterError> {
        let bytes = self.get(address, path).await?;
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    async fn index(&self, address: SocketAddrV4) -> Result<page::Index, RouterError> {
        let page = match self.page(address, "graphs/").await {
            Ok(page) => page,
            Err(RouterError::Closed) => String::new(),
            Err(error) => return Err(error),
        };
        match page::index(&page) {
            Some(index) if !index.interfaces.is_empty() => Ok(index),
            Some(_) => Err(RouterError::Closed),
            None if self.is_router(address).await => Err(RouterError::Closed),
            None => Err(RouterError::Stranger),
        }
    }

    async fn is_router(&self, address: SocketAddrV4) -> bool {
        let page = self.page(address, "").await;
        page.is_ok_and(|page| page::is_of_router_os(&page))
    }

    async fn health(
        &self,
        address: SocketAddrV4,
        index: &page::Index,
    ) -> Result<Health, RouterError> {
        let mut health = Health::default();
        if index.has_processor {
            health.processor = page::processor(&self.page(address, "graphs/cpu/").await?);
        }
        if index.has_memory {
            health.memory = page::part(&self.page(address, "graphs/ram/").await?);
        }
        if index.has_disk {
            health.disk = page::part(&self.page(address, "graphs/hdd/").await?);
        }
        Ok(health)
    }

    /// Who is behind an open door, if it is a router.
    pub(crate) async fn greet(&self, address: SocketAddrV4) -> Option<Found> {
        match self.index(address).await {
            Ok(_) => Some(true),
            Err(RouterError::Closed) => Some(false),
            Err(_) => None,
        }
        .map(|is_open| Found { address, is_open })
    }
}

#[async_trait]
impl RouterPort for HttpRouters {
    async fn look_around(&self) -> Vec<Found> {
        discovery::look_around(self).await
    }

    async fn meet(&self, address: SocketAddrV4) -> Result<Vec<Interface>, RouterError> {
        Ok(self.index(address).await?.interfaces)
    }

    async fn read(&self, address: SocketAddrV4) -> Result<Reading, RouterError> {
        let index = self.index(address).await?;
        let health = self.health(address, &index).await?;
        let mut interfaces = Vec::new();
        for interface in index.interfaces {
            let path = format!("graphs/iface/{}/", interface.path);
            let page = self.page(address, &path).await?;
            let summary = page::summary(&page, Period::Day).ok_or(RouterError::Nonsense)?;
            interfaces.push((interface, summary.now));
        }
        Ok(Reading { health, interfaces })
    }

    async fn graph(
        &self,
        address: SocketAddrV4,
        path: &str,
        period: Period,
    ) -> Result<Graph, RouterError> {
        let file = match period {
            Period::Day => "daily",
            Period::Week => "weekly",
            Period::Month => "monthly",
            Period::Year => "yearly",
        };
        let folder = format!("graphs/iface/{path}/");
        let page = self.page(address, &folder).await?;
        let summary = page::summary(&page, period).ok_or(RouterError::Nonsense)?;
        let drawn = self.get(address, &format!("{folder}{file}.gif")).await?;
        let heights = picture::heights(&drawn[..]).ok_or(RouterError::Nonsense)?;
        Ok(Graph::read(period, &heights.green, &heights.blue, &summary))
    }
}
