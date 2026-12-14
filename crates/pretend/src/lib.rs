//! A made-up MikroTik router that shows its graphs, for tests and for a look at the interface.
//!
//! Its pages and pictures have the form of the real ones. The traffic is computed, not recorded.

mod drawing;
mod pages;
mod series;

use std::net::{SocketAddr, SocketAddrV4};
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::extract::{Path, State};
use axum::http::{StatusCode, header};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::get;

pub use drawing::picture;
pub use series::{Series, series};

/// The interfaces of the router. The first port leads to the internet.
pub const INTERFACES: [&str; 7] = [
    "bridge", "ether1", "ether2", "ether3", "ether4", "ether5", "lo",
];

/// How the router behaves towards who asks. A closed one has a page to log in and no graphs, a
/// stranger is no router at all, and a confused one answers with words that mean nothing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Mood {
    #[default]
    Open,
    Closed,
    Stranger,
    Confused,
}

/// A router on this machine. It stops when this is dropped.
#[derive(Debug)]
pub struct PretendRouter {
    address: SocketAddrV4,
    mood: Arc<Mutex<Mood>>,
    running: tokio::task::JoinHandle<()>,
}

impl Drop for PretendRouter {
    fn drop(&mut self) {
        self.running.abort();
    }
}

type Shared = State<Arc<Mutex<Mood>>>;

impl PretendRouter {
    /// Starts on a free port of this machine.
    pub async fn start() -> std::io::Result<Self> {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let SocketAddr::V4(address) = listener.local_addr()? else {
            return Err(std::io::ErrorKind::AddrNotAvailable.into());
        };
        let mood = Arc::new(Mutex::new(Mood::default()));
        let router = router(mood.clone());
        let running = tokio::spawn(async move {
            let _ = axum::serve(listener, router).await;
        });
        Ok(Self {
            address,
            mood,
            running,
        })
    }

    pub fn address(&self) -> SocketAddrV4 {
        self.address
    }

    pub fn feel(&self, mood: Mood) {
        *self.mood.lock().expect("mood") = mood;
    }
}

fn router(mood: Arc<Mutex<Mood>>) -> Router {
    Router::new()
        .route("/", get(front))
        .route("/graphs/", get(index))
        .route("/graphs/{resource}/", get(resource))
        .route("/graphs/iface/{name}/", get(interface))
        .route("/graphs/iface/{name}/{file}", get(graph))
        .with_state(mood)
}

fn mood(shared: &Shared) -> Mood {
    *shared.0.lock().expect("mood")
}

/// What is said instead of a page of the graphs, when there is one.
fn instead(shared: &Shared) -> Option<Response> {
    match mood(shared) {
        Mood::Open => None,
        Mood::Closed | Mood::Stranger => Some(StatusCode::NOT_FOUND.into_response()),
        Mood::Confused => Some(Html("<h1>RouterOS</h1>?").into_response()),
    }
}

async fn front(shared: Shared) -> Html<&'static str> {
    Html(match mood(&shared) {
        Mood::Stranger => "<title>Printer</title>",
        _ => "<title>RouterOS</title>",
    })
}

async fn index(shared: Shared) -> Response {
    if mood(&shared) == Mood::Confused {
        return Html(pages::index(&INTERFACES)).into_response();
    }
    instead(&shared).unwrap_or_else(|| Html(pages::index(&INTERFACES)).into_response())
}

async fn resource(shared: Shared, Path(name): Path<String>) -> Response {
    if let Some(answer) = instead(&shared) {
        return answer;
    }
    match pages::resource(&name) {
        Some(page) => Html(page).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn interface(shared: Shared, Path(name): Path<String>) -> Response {
    if let Some(answer) = instead(&shared) {
        return answer;
    }
    if !INTERFACES.contains(&name.as_str()) {
        return StatusCode::NOT_FOUND.into_response();
    }
    Html(pages::interface(&name)).into_response()
}

async fn graph(shared: Shared, Path((name, file)): Path<(String, String)>) -> Response {
    if let Some(answer) = instead(&shared) {
        return answer;
    }
    let Some(step) = pages::STEPS.iter().position(|(one, ..)| *one == file) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let drawn = series(&name, step).drawn();
    ([(header::CONTENT_TYPE, "image/gif")], drawn).into_response()
}
