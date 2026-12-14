use std::convert::Infallible;
use std::path::Path;
use std::sync::Arc;

use futures::Stream;
use open_home_plugin::protocol::{Caller, Failure, FailureCode, Level};
use open_home_plugin::view::axum::extract::{Path as Segment, State};
use open_home_plugin::view::axum::response::sse::{Event, KeepAlive, Sse};
use open_home_plugin::view::axum::response::{IntoResponse, Response};
use open_home_plugin::view::axum::routing::{get, patch, post, put};
use open_home_plugin::view::axum::{Json, Router};
use open_home_plugin::view::{Person, Problem, files};
use open_mikrotik_app::RouterError;
use open_mikrotik_domain::{Router as Device, RouterId};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::sync::broadcast::error::RecvError;

use crate::MikroTikPlugin;
use crate::plugin::failure;
use crate::show;

type Plugin = State<Arc<MikroTikPlugin>>;

/// The page of the plugin and what it asks. `web` is the folder of the page.
pub fn view(plugin: Arc<MikroTikPlugin>, web: &Path) -> Router {
    Router::new()
        .route("/api/home", get(home))
        .route("/api/changes", get(changes))
        .route("/api/around", get(around))
        .route("/api/routers", post(add))
        .route("/api/routers/{id}", patch(rename).delete(forget))
        .route("/api/routers/{id}/internet", put(choose))
        .with_state(plugin)
        .merge(files(web))
}

/// Only who looks after the plugin may make it ask an address.
fn manage(caller: &Caller) -> Result<(), Response> {
    if caller.may_all(Level::Manage) {
        return Ok(());
    }
    let refused = Failure::new(FailureCode::Refused, "you may not do this here");
    Err(Problem(refused).into_response())
}

/// A failure with the code of the app, so the page can tell a closed router from a silent one.
fn trouble(error: impl Into<RouterError>) -> Response {
    let error = error.into();
    let status = Problem(failure(&error)).into_response().status();
    let body = json!({ "code": error.code(), "message": error.to_string() });
    (status, Json(body)).into_response()
}

async fn home(State(plugin): Plugin, Person(caller): Person) -> Json<Value> {
    let states = plugin.routers().states();
    let routers = states
        .iter()
        .filter(|state| caller.may(state.router.id.as_str(), Level::View))
        .map(show::state);
    Json(json!({
        "routers": routers.collect::<Vec<_>>(),
        "mayManage": caller.may_all(Level::Manage),
    }))
}

/// Says that something changed, and nothing else. The page then asks for what it may see.
async fn changes(
    State(plugin): Plugin,
    Person(_): Person,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let changes = plugin.routers().changes();
    let events = futures::stream::unfold(changes, |mut changes| async move {
        match changes.recv().await {
            Err(RecvError::Closed) => None,
            Ok(()) | Err(RecvError::Lagged(_)) => {
                Some((Ok(Event::default().data("changed")), changes))
            }
        }
    });
    Sse::new(events).keep_alive(KeepAlive::default())
}

async fn around(State(plugin): Plugin, Person(caller): Person) -> Result<Json<Value>, Response> {
    manage(&caller)?;
    let found = plugin.routers().look_around().await;
    let found = found.iter().map(|one| {
        let address = one.address.to_string();
        json!({ "address": address.trim_end_matches(":80"), "isOpen": one.is_open })
    });
    Ok(Json(found.collect()))
}

#[derive(Deserialize)]
struct NewRouter {
    address: String,
    name: String,
}

async fn add(
    State(plugin): Plugin,
    Person(caller): Person,
    Json(NewRouter { address, name }): Json<NewRouter>,
) -> Result<Json<Value>, Response> {
    manage(&caller)?;
    let address = Device::parse_address(&address).map_err(trouble)?;
    let id = plugin.routers().add(address, &name).await;
    let id = id.map_err(trouble)?;
    Ok(Json(json!({ "id": id.as_str() })))
}

#[derive(Deserialize)]
struct NewName {
    name: String,
}

async fn rename(
    State(plugin): Plugin,
    Person(caller): Person,
    Segment(id): Segment<String>,
    Json(NewName { name }): Json<NewName>,
) -> Result<(), Response> {
    manage(&caller)?;
    let renamed = plugin.routers().rename(&RouterId::new(id), &name).await;
    renamed.map_err(trouble)
}

async fn forget(
    State(plugin): Plugin,
    Person(caller): Person,
    Segment(id): Segment<String>,
) -> Result<(), Response> {
    manage(&caller)?;
    let forgotten = plugin.routers().forget(&RouterId::new(id)).await;
    forgotten.map_err(trouble)
}

#[derive(Deserialize)]
struct Chosen {
    path: String,
}

async fn choose(
    State(plugin): Plugin,
    Person(caller): Person,
    Segment(id): Segment<String>,
    Json(Chosen { path }): Json<Chosen>,
) -> Result<(), Response> {
    manage(&caller)?;
    let chosen = plugin.routers().choose(&RouterId::new(id), &path).await;
    chosen.map_err(trouble)
}
