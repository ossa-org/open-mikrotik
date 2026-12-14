use open_mikrotik_domain::{Interface, Part, Period, Summary, Traffic};

const MAIN_TITLE: &str = "Traffic and system resource graphing";
const KIB: f64 = 1024.0;

/// What the first page lists. Nothing, when it is a page of something else.
pub struct Index {
    pub has_processor: bool,
    pub has_memory: bool,
    pub has_disk: bool,
    pub interfaces: Vec<Interface>,
}

/// Whether a page comes from RouterOS, whatever it shows.
pub fn is_of_router_os(page: &str) -> bool {
    page.contains("RouterOS") || page.contains("MikroTik") || page.contains("mikrotik")
}

pub fn index(page: &str) -> Option<Index> {
    if !page.contains(MAIN_TITLE) {
        return None;
    }
    let links: Vec<_> = links(page).collect();
    let has = |name: &str| links.iter().any(|(path, _)| last_part(path) == name);
    let interfaces = links.iter().filter(|(path, _)| path.contains("iface/"));
    Some(Index {
        has_processor: has("cpu"),
        has_memory: has("ram"),
        has_disk: has("hdd"),
        interfaces: interfaces
            .map(|(path, name)| Interface {
                name: without_entities(name),
                path: last_part(path).to_owned(),
            })
            .filter(|one| !one.path.is_empty() && !one.path.starts_with('.'))
            .collect(),
    })
}

fn last_part(path: &str) -> &str {
    let path = path.trim_end_matches('/');
    path.rsplit('/').next().unwrap_or_default()
}

fn links(page: &str) -> impl Iterator<Item = (&str, &str)> {
    page.split("<a href=").skip(1).filter_map(|rest| {
        let quote = rest
            .chars()
            .next()
            .filter(|one| matches!(one, '\'' | '"'))?;
        let (path, rest) = rest[1..].split_once(quote)?;
        let name = rest.split_once('>')?.1.split('<').next()?;
        Some((path, name))
    })
}

fn without_entities(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

fn without_tags(page: &str) -> String {
    let mut parts = page.split('<');
    let first = parts.next().unwrap_or_default().to_owned();
    parts.fold(first, |mut text, part| {
        text.push_str(part.split_once('>').map_or("", |(_, rest)| rest));
        text
    })
}

/// The text under the graph of a period.
fn under(page: &str, period: Period) -> Option<String> {
    let title = match period {
        Period::Day => "\"Daily\" Graph",
        Period::Week => "\"Weekly\" Graph",
        Period::Month => "\"Monthly\" Graph",
        Period::Year => "\"Yearly\" Graph",
    };
    let text = without_tags(page);
    let rest = text.split_once(title)?.1;
    let end = rest.find("\" Graph").unwrap_or(rest.len());
    Some(rest[..end].to_owned())
}

fn written<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let rest = text.split_once(&format!("{name}:"))?.1;
    Some(rest.split([';', '\n', ',']).next()?.trim())
}

/// Bits in a second, such as `581.53Kb`.
fn bits(text: &str) -> Option<f64> {
    let (number, unit) = split(text)?;
    let times = match unit.trim_end_matches("ps") {
        "b" => 1.0,
        "Kb" | "kb" => 1e3,
        "Mb" => 1e6,
        "Gb" => 1e9,
        "Tb" => 1e12,
        _ => return None,
    };
    Some(number * times)
}

/// Bytes, such as `256.00MiB`.
fn bytes(text: &str) -> Option<f64> {
    let (number, unit) = split(text)?;
    let times = match unit {
        "B" => 1.0,
        "KiB" | "kB" => KIB,
        "MiB" | "MB" => KIB * KIB,
        "GiB" | "GB" => KIB * KIB * KIB,
        _ => return None,
    };
    Some(number * times)
}

fn split(text: &str) -> Option<(f64, &str)> {
    let end = text
        .find(|one: char| !one.is_ascii_digit() && one != '.')
        .unwrap_or(text.len());
    Some((text[..end].parse().ok()?, text[end..].trim()))
}

/// What is written about an interface under the graph of a period.
pub fn summary(page: &str, period: Period) -> Option<Summary> {
    let text = under(page, period)?;
    let traffic = |name: &str| {
        Some(Traffic {
            down: bits(written(&text, &format!("{name} In"))?)?,
            up: bits(written(&text, &format!("{name} Out"))?)?,
        })
    };
    Some(Summary {
        most: traffic("Max")?,
        average: traffic("Average")?,
        now: traffic("Current")?,
    })
}

/// The load of the processor in percent.
pub fn processor(page: &str) -> Option<f64> {
    let text = under(page, Period::Day)?;
    written(&text, "Current")?.strip_suffix('%')?.parse().ok()
}

/// How full the memory or the disk is.
pub fn part(page: &str) -> Option<Part> {
    let text = without_tags(page);
    let size = written(&text, "Memory Size").or_else(|| written(&text, "Total disk space"))?;
    let text = under(page, Period::Day)?;
    let now = written(&text, "Current")?;
    let used = now.split_once('(')?.1.split('%').next()?;
    Some(Part {
        size: bytes(size)?,
        used: used.parse().ok()?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_interface_may_have_an_odd_name() {
        let page = format!(
            "<h1>{MAIN_TITLE}</h1><li><a href='/graphs/iface/%3Cl2tp%2Dann%3E/'>&lt;l2tp-ann&gt;</a>\
             <li><a href=\"iface/ether1/\">ether1</a><li><a href='/graphs/queue/all/'>all</a>\
             <li><a href='/graphs/iface/../'>up</a><a href=x>y</a>"
        );
        let index = index(&page).expect("index");
        assert_eq!(index.interfaces.len(), 2);
        assert_eq!(index.interfaces[0].name, "<l2tp-ann>");
        assert_eq!(index.interfaces[0].path, "%3Cl2tp%2Dann%3E");
        assert_eq!(index.interfaces[1].path, "ether1");
        assert!(!index.has_processor);
    }

    #[test]
    fn numbers_come_in_many_sizes() {
        for (text, expected) in [
            ("0b", Some(0.0)),
            ("26b", Some(26.0)),
            ("581.53Kb", Some(581_530.0)),
            ("42.29Mb", Some(42_290_000.0)),
            ("1.2Gbps", Some(1_200_000_000.0)),
            ("x", None),
            ("5 apples", None),
        ] {
            assert_eq!(bits(text), expected, "{text}");
        }
        assert_eq!(bytes("16.00MiB"), Some(16_777_216.0));
        assert_eq!(bytes("2GiB"), Some(2_147_483_648.0));
        assert_eq!(bytes("3 apples"), None);
    }

    #[test]
    fn a_page_of_something_else_says_nothing() {
        let page = "<html><h1>Welcome</h1></html>";
        assert!(index(page).is_none());
        assert!(!is_of_router_os(page));
        assert_eq!(summary(page, Period::Day), None);
        assert_eq!(processor(page), None);
        assert_eq!(part(page), None);
    }
}
