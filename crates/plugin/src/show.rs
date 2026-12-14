use open_mikrotik_app::State;
use open_mikrotik_domain::{Graph, Part, Traffic};
use serde_json::{Map, Value, json};

/// As many points as a widget has room for. A peak never falls between two of them.
const POINTS: usize = 120;

fn traffic(of: Traffic) -> Value {
    json!({ "down": of.down.round(), "up": of.up.round() })
}

fn graph(graph: &Graph) -> Value {
    let thinned = |values: &[f64]| -> Vec<f64> {
        let in_one = values.len().div_ceil(POINTS).max(1);
        values
            .rchunks(in_one)
            .rev()
            .map(|some| some.iter().copied().fold(0.0, f64::max).round())
            .collect()
    };
    let columns = u32::try_from(graph.down.len()).unwrap_or(u32::MAX);
    json!({
        "down": thinned(&graph.down),
        "up": thinned(&graph.up),
        "most": traffic(graph.most()),
        "total": traffic(graph.total()),
        "seconds": columns.saturating_mul(graph.period.step()),
    })
}

fn part(of: Part) -> Value {
    json!({ "size": of.size, "used": of.used })
}

/// A router as the page draws it.
pub fn state(state: &State) -> Value {
    let reading = state.reading.as_ref();
    let health = reading.map(|reading| reading.health);
    let graphs: Map<_, _> = state
        .graphs
        .iter()
        .map(|(period, one)| (period.name().to_owned(), graph(one)))
        .collect();
    let ports: Vec<_> = state
        .ports()
        .into_iter()
        .map(|(interface, now)| {
            json!({
                "name": interface.name,
                "path": interface.path,
                "isInternet": interface.path == state.router.internet,
                "now": traffic(*now),
            })
        })
        .collect();
    let trouble = state.trouble.as_ref();
    json!({
        "id": state.router.id.as_str(),
        "name": state.router.name,
        "address": state.router.address.to_string().trim_end_matches(":80"),
        "trouble": trouble.map(|error| json!({ "code": error.code(), "message": error.to_string() })),
        "internet": state.internet().map(traffic),
        "processor": health.and_then(|health| health.processor),
        "memory": health.and_then(|health| health.memory).map(part),
        "disk": health.and_then(|health| health.disk).map(part),
        "ports": ports,
        "interfaces": reading.map(|reading| {
            let interfaces = reading.interfaces.iter().map(|one| &one.0);
            interfaces
                .map(|one| json!({ "name": one.name, "path": one.path }))
                .collect::<Vec<_>>()
        }),
        "graphs": graphs,
    })
}
