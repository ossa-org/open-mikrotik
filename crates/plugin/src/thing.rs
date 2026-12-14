use open_home_plugin::protocol::{Kind, Property, Schema, Thing, WidgetSize, WidgetSpec};
use open_mikrotik_app::State;
use open_mikrotik_domain::Period;

const MEGA: f64 = 1e6;
const GIGA: f64 = 1e9;

fn tenths(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

/// A router as the portal sees it. It has only what the router keeps graphs of.
pub fn describe(state: &State) -> Thing {
    let id = state.router.id.as_str();
    let mut thing = Thing::new(id, &state.router.name)
        .is(Kind::SENSOR)
        .available(state.trouble.is_none() && state.reading.is_some())
        .view(format!("/?router={id}"));
    let speed = |title: &str| {
        Property::new(Schema::number(0.0, 1_000_000.0))
            .titled(title)
            .unit("Mb/s")
    };
    let internet = state.internet();
    let down = internet.map(|traffic| tenths(traffic.down / MEGA));
    let up = internet.map(|traffic| tenths(traffic.up / MEGA));
    let day = state.graphs.get(&Period::Day);
    let downloaded = day.map(|graph| tenths(graph.total().down / GIGA));
    let data = Property::new(Schema::number(0.0, 1_000_000.0))
        .titled("Downloaded in 24 hours")
        .unit("GB");
    thing = thing
        .property("download", speed("Download"), down)
        .property("upload", speed("Upload"), up)
        .property("downloaded", data, downloaded);
    let health = state.reading.as_ref().map(|reading| reading.health);
    let health = health.unwrap_or_default();
    for (name, title, share) in [
        ("processor", "Processor", health.processor),
        ("memory", "Memory", health.memory.map(|part| part.used)),
        ("disk", "Disk", health.disk.map(|part| part.used)),
    ] {
        if let Some(share) = share {
            let property = Property::new(Schema::number(0.0, 100.0))
                .titled(title)
                .unit("%");
            thing = thing.property(name, property, share.round().clamp(0.0, 100.0));
        }
    }
    with_widgets(thing, id)
}

fn with_widgets(mut thing: Thing, id: &str) -> Thing {
    use WidgetSize::{Large, Mini, Small, Wide};

    let offers: [(&str, &str, WidgetSize, &str); 8] = [
        ("download", "Download", Mini, "How fast data comes in now"),
        ("router", "Router", Mini, "Whether the router answers"),
        (
            "internet",
            "Internet now",
            Small,
            "How fast data comes in and goes out",
        ),
        (
            "data",
            "Data of 24 hours",
            Small,
            "How much came in over the last day",
        ),
        ("day", "Last 24 hours", Wide, "The traffic of the last day"),
        (
            "resources",
            "Load of the router",
            Wide,
            "Processor, memory and disk",
        ),
        ("ports", "Ports", Wide, "Which ports have traffic"),
        (
            "all",
            "Internet",
            Large,
            "Traffic of a day, a week, a month or a year",
        ),
    ];
    for (name, title, size, about) in offers {
        let view = format!("/?router={id}&widget={name}");
        let widget = WidgetSpec::new(title, view, &[size]).description(about);
        let widget = if name == "all" {
            widget.interactive()
        } else {
            widget
        };
        thing = thing.widget(name, widget);
    }
    thing
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use open_home_plugin::testing::check;
    use open_mikrotik_app::testing::{ADDRESS, FakeRouters};
    use open_mikrotik_app::{RouterError, Routers};

    use super::*;

    #[tokio::test]
    async fn a_router_has_what_it_keeps_graphs_of() {
        let fake = Arc::new(FakeRouters::default());
        let routers = Routers::start(fake.ports()).await.expect("start");
        routers.add(ADDRESS, "Router").await.expect("add");
        let thing = describe(&routers.states()[0]);
        check(&thing);
        assert!(thing.available);
        assert_eq!(thing.values["download"], 0.6);
        assert_eq!(thing.values["memory"], 24.0);
        assert!(!thing.values.contains_key("disk"));
        assert_eq!(thing.widgets.len(), 8);

        fake.fail(Some(RouterError::Unreachable));
        fake.wait(10_000);
        routers.read_what_is_due().await;
        let thing = describe(&routers.states()[0]);
        check(&thing);
        assert!(!thing.available);
        assert!(thing.values["download"].is_null());
    }
}
