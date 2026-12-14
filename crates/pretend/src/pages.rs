use crate::series::series;

pub const STEPS: [(&str, &str); 4] = [
    ("daily.gif", "\"Daily\" Graph (5 Minute Average)"),
    ("weekly.gif", "\"Weekly\" Graph (30 Minute Average)"),
    ("monthly.gif", "\"Monthly\" Graph (2 Hour Average)"),
    ("yearly.gif", "\"Yearly\" Graph (1 Day Average)"),
];

const IN: &str = "<span style=\"color: #00cc00\">In</span>";
const OUT: &str = "<span style=\"color: #0000cc\">Out</span>";

fn page(title: &str, body: &str) -> String {
    format!(
        "<!doctype html>\n<html lang=en>\n<title>{title} | MikroTik | RouterOS</title>\n\n{body}"
    )
}

pub fn index(interfaces: &[&str]) -> String {
    let links: String = interfaces
        .iter()
        .map(|name| format!("<li><a href='/graphs/iface/{name}/'>{name}</a>\n"))
        .collect();
    let body = format!(
        "<h1>Traffic and system resource graphing</h1>\n\n<h2>Resources</h2>\n<ul>\n\
         <li><a href='cpu/'>CPU usage</a>\n<li><a href='ram/'>Memory usage</a>\n\
         <li><a href='hdd/'>Disk usage</a>\n</ul>\n<h2>Interfaces</h2>\n\
         You have access to {} interfaces:<br>\n<ul>\n{links}</ul>\n",
        interfaces.len()
    );
    page("Graphing", &body)
}

fn boxes(text: impl Fn(usize) -> String) -> String {
    let drawn = STEPS.iter().enumerate().map(|(step, (file, title))| {
        format!(
            "<div class=\"box\">\n  <h3>{title}</h3>\n  <img src='{file}' alt=\"Graph\"><br>\n  \
             <p>{}\n  </p>\n</div>\n\n",
            text(step)
        )
    });
    drawn.collect()
}

/// The processor, the memory or the disk.
pub fn resource(name: &str) -> Option<String> {
    let (title, size, text) = match name {
        "cpu" => ("CPU Usage", "", "Max: 34%; Average: 3%; Current: 4%; "),
        "ram" => (
            "Memory Usage Graphing",
            "<li>Memory Size: 1024.00MiB\n",
            "Max: 402.00MiB (39.2%); Average: 390.10MiB (38.0%); Current: 389.12MiB (38.0%); ",
        ),
        "hdd" => (
            "Disk Usage Graphing",
            "<li>Total disk space: 128.00MiB\n",
            "Max: 33.00MiB (25.7%); Average: 32.00MiB (25.0%); Current: 32.64MiB (25.5%); ",
        ),
        _ => return None,
    };
    let boxes = boxes(|_| format!("<em>{text}</em>"));
    let body = format!("<h1>{title}</h1>\n<ul>\n{size}</ul>\n{boxes}");
    Some(page(title, &body))
}

fn bits(value: f64) -> String {
    for (size, unit) in [(1e9, "Gb"), (1e6, "Mb"), (1e3, "Kb")] {
        if value >= size {
            return format!("{:.2}{unit}", value / size);
        }
    }
    format!("{value:.0}b")
}

pub fn interface(name: &str) -> String {
    let text = |step| {
        let series = series(name, step);
        let line = |direction: &str, values: &[f64]| {
            let most = values.iter().copied().fold(0.0, f64::max);
            let count = f64::from(u32::try_from(values.len()).unwrap_or(1));
            let average = values.iter().sum::<f64>() / count;
            let now = values.last().copied().unwrap_or(0.0);
            format!(
                "<em>Max {direction}: {}; Average {direction}: {}; Current {direction}: {}; </em>",
                bits(most),
                bits(average),
                bits(now)
            )
        };
        let [down, up] = [line(IN, &series.down), line(OUT, &series.up)];
        format!("{down}\n    <br>\n{up}")
    };
    let body = format!(
        "<h1>Interface &lt;{name}&gt; Statistics</h1>\n{}",
        boxes(text)
    );
    page("Interface Traffic Graphing", &body)
}
