//! The plugin between a portal and a router that only exist in this test.
#![cfg(unix)]

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use http_body_util::BodyExt;
use open_home_plugin::documents::Archive;
use open_home_plugin::protocol::{Act, Caller, Manifest, Thing};
use open_home_plugin::testing::FakeHome;
use open_home_plugin::view::axum::Router;
use open_home_plugin::view::axum::body::Body;
use open_home_plugin::view::axum::http::{Method, Request, StatusCode};
use open_mikrotik_app::{Ports, Routers};
use open_mikrotik_infrastructure::{DocumentStore, HttpRouters, MODEL, SystemClock};
use open_mikrotik_plugin::{MikroTikPlugin, view};
use open_mikrotik_pretend::{Mood, PretendRouter};
use serde_json::{Value, json};
use tower::ServiceExt;

const ALA: &str = r#"{"person":"Ala","all":"manage"}"#;
const PATIENCE: Duration = Duration::from_secs(5);

struct Stage {
    portal: FakeHome,
    router: PretendRouter,
    view: Router,
}

async fn start() -> Stage {
    let (portal, home) = FakeHome::start(MODEL.app).await.expect("portal");
    let router = PretendRouter::start().await.expect("router");
    let routers = Routers::start(Ports {
        routers: Arc::new(HttpRouters::new().expect("client")),
        store: Arc::new(DocumentStore::new(
            home.documents(MODEL).await.expect("documents"),
        )),
        clock: Arc::new(SystemClock),
    });
    let plugin = MikroTikPlugin::start(home.clone(), routers.await.expect("routers"));
    home.attach(plugin.clone());
    let view = view(plugin, Path::new("../../web"));
    Stage {
        portal,
        router,
        view,
    }
}

impl Stage {
    async fn thing(&self, title: &str, is_so: impl Fn(&Thing) -> bool) -> Thing {
        let look = async {
            loop {
                let things = self.portal.things();
                let found = things.into_iter().find(|thing| thing.title == title);
                if let Some(thing) = found.filter(|thing| is_so(thing)) {
                    return thing;
                }
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        };
        tokio::time::timeout(PATIENCE, look).await.expect("in time")
    }

    async fn ask(
        &self,
        caller: &str,
        method: Method,
        path: &str,
        body: Value,
    ) -> (StatusCode, Value) {
        let request = Request::builder()
            .method(method)
            .uri(path)
            .header(Caller::HEADER, caller)
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()));
        let answer = self.view.clone().oneshot(request.expect("request")).await;
        let answer = answer.expect("answer");
        let status = answer.status();
        let body = answer.into_body().collect().await.expect("body").to_bytes();
        (status, serde_json::from_slice(&body).unwrap_or_default())
    }

    async fn add(&self) -> (StatusCode, Value) {
        let body = json!({ "address": self.router.address().to_string(), "name": "Router" });
        self.ask(ALA, Method::POST, "/api/routers", body).await
    }

    async fn home(&self) -> Value {
        self.ask(ALA, Method::GET, "/api/home", Value::Null).await.1
    }
}

#[test]
fn the_manifest_names_this_version() {
    let manifest = Manifest::parse(include_str!("../../../open-home.json")).expect("manifest");
    assert_eq!(manifest.id.to_string(), MODEL.app);
    assert_eq!(manifest.version, MODEL.version);
}

fn words(path: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(path).expect("file");
    let words: BTreeMap<String, String> = serde_json::from_str(&text).expect("words");
    assert!(words.values().all(|word| !word.is_empty()), "{path:?}");
    words.into_keys().collect()
}

#[test]
fn every_language_has_the_same_words() {
    let folder = Path::new("../../web/languages");
    let polish = words(&folder.join("pl.json"));
    for file in std::fs::read_dir(folder).expect("languages") {
        let path = file.expect("file").path();
        assert_eq!(words(&path), polish, "{path:?}");
    }
    for script in ["page", "faces", "setup", "words"] {
        let text = std::fs::read_to_string(format!("../../web/{script}.js")).expect("script");
        for word in text
            .split("say(\"")
            .skip(1)
            .filter_map(|rest| rest.split('"').next())
        {
            assert!(polish.iter().any(|known| known == word), "{word}");
        }
    }
}

#[tokio::test]
async fn a_router_becomes_a_thing_with_words_in_every_language() {
    let stage = start().await;
    assert_eq!(stage.home().await["routers"], json!([]));
    let (status, added) = stage.add().await;
    assert_eq!(status, StatusCode::OK, "{added}");
    let thing = stage.thing("Router", |thing| thing.available).await;
    assert_eq!(added["id"], thing.id.as_str());
    assert_eq!(thing.values["processor"], 4.0);
    assert!(thing.values["downloaded"].as_f64().expect("data") > 1.0);
    let known = words(Path::new("../../web/languages/pl.json"));
    let properties = thing
        .properties
        .values()
        .filter_map(|one| one.title.clone());
    let widgets = thing.widgets.values();
    let widgets = widgets.flat_map(|one| [Some(one.title.clone()), one.description.clone()]);
    for word in properties.chain(widgets.flatten()) {
        assert!(known.contains(&word), "{word}");
    }
    let refused = stage
        .portal
        .act(&Act::write(&thing.id, "download", 5))
        .await;
    assert!(refused.is_err());

    let home = stage.home().await;
    let router = &home["routers"][0];
    assert_eq!(router["ports"].as_array().expect("ports").len(), 5);
    assert_eq!(router["ports"][0]["isInternet"], true);
    for period in ["day", "week", "month", "year"] {
        let points = router["graphs"][period]["down"].as_array().expect("points");
        assert!((90..=120).contains(&points.len()), "{period}");
    }
    let (status, again) = stage.add().await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(again["code"], "already-here");
}

#[tokio::test]
async fn a_closed_router_is_told_apart_from_other_devices() {
    let stage = start().await;
    for (mood, code) in [(Mood::Closed, "closed"), (Mood::Stranger, "stranger")] {
        stage.router.feel(mood);
        let (status, refused) = stage.add().await;
        assert!(!status.is_success());
        assert_eq!(refused["code"], code);
    }
    for address in ["8.8.8.8", "localhost", "router.lan"] {
        let body = json!({ "address": address, "name": "Router" });
        let (status, _) = stage.ask(ALA, Method::POST, "/api/routers", body).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{address}");
    }
    assert!(stage.portal.things().is_empty());
}

#[tokio::test]
async fn a_router_is_changed_and_forgotten_on_the_page() {
    let stage = start().await;
    let (_, added) = stage.add().await;
    let path = format!("/api/routers/{}", added["id"].as_str().expect("id"));
    let name = json!({ "name": "Attic" });
    let (status, _) = stage.ask(ALA, Method::PATCH, &path, name).await;
    assert_eq!(status, StatusCode::OK);
    stage.thing("Attic", |_| true).await;
    let internet = format!("{path}/internet");
    for (port, expected) in [
        ("ether5", StatusCode::OK),
        ("ether9", StatusCode::UNPROCESSABLE_ENTITY),
    ] {
        let body = json!({ "path": port });
        let (status, _) = stage.ask(ALA, Method::PUT, &internet, body).await;
        assert_eq!(status, expected);
    }
    assert_eq!(
        stage.home().await["routers"][0]["ports"][0]["name"],
        "ether5"
    );
    for expected in [StatusCode::OK, StatusCode::NOT_FOUND] {
        let (status, _) = stage.ask(ALA, Method::DELETE, &path, Value::Null).await;
        assert_eq!(status, expected);
    }
    assert_eq!(stage.home().await["routers"], json!([]));
}

#[tokio::test]
async fn a_guest_sees_only_a_shared_router_and_changes_nothing() {
    let stage = start().await;
    let (_, added) = stage.add().await;
    let id = added["id"].as_str().expect("id");
    let guest = json!({ "person": "Jan", "things": { id: "control" } }).to_string();
    let stranger = json!({ "person": "Ola", "things": { "other": "view" } }).to_string();
    for (who, count) in [(&guest, 1), (&stranger, 0)] {
        let (_, home) = stage.ask(who, Method::GET, "/api/home", Value::Null).await;
        assert_eq!(home["routers"].as_array().expect("routers").len(), count);
        assert_eq!(home["mayManage"], false);
    }
    let path = format!("/api/routers/{id}");
    for (method, path, body) in [
        (Method::GET, "/api/around".to_owned(), Value::Null),
        (
            Method::POST,
            "/api/routers".to_owned(),
            json!({ "address": "192.168.88.1", "name": "Router" }),
        ),
        (Method::PATCH, path.clone(), json!({ "name": "Mine" })),
        (
            Method::PUT,
            format!("{path}/internet"),
            json!({ "path": "ether2" }),
        ),
        (Method::DELETE, path.clone(), Value::Null),
    ] {
        let (status, _) = stage.ask(&guest, method, &path, body).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{path}");
    }
}

#[tokio::test]
async fn a_backup_brings_the_routers_back() {
    let stage = start().await;
    stage.add().await;
    let backup = Archive::make(stage.portal.documents(), MODEL.app, MODEL.version).await;
    let fresh = start().await;
    assert!(fresh.portal.things().is_empty());
    let import = fresh.portal.import(&backup.expect("backup")).await;
    import.expect("import");
    fresh.thing("Router", |thing| thing.available).await;
    fresh.portal.stop().await.expect("stop");
}
