<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/banner-dark.svg">
  <img src="docs/images/banner-light.svg" width="100%" alt="Open MikroTik. Your router in numbers, next to the things in your home. A router, a gauge, a laptop and Open Home connect to the Open MikroTik mark, a network socket whose contacts are the bars of a chart.">
</picture>

A plugin of [Open Home](https://github.com/ossa-org/open-home).

[![CI](https://github.com/ossa-org/open-mikrotik/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/ossa-org/open-mikrotik/actions/workflows/ci.yml)
[![Licence](https://img.shields.io/badge/Licence-MIT%20or%20Apache--2.0-555?labelColor=333)](#license)

[Why](#why) · [What it does](#what-it-does) · [Getting started](#getting-started) · [Contributing](#contributing)

</div>

> [!NOTE]
> Open MikroTik has no release yet.

## Why

A router knows how much the home downloads, when, and whether it keeps up. It tells that only to whoever opens its settings.

[Open Home](https://github.com/ossa-org/open-home) is a portal for the things in your home that runs on your own machine. Open MikroTik puts those numbers on its dashboard, next to everything else. It needs no account in the router and cannot change anything there: it reads the graphs that RouterOS draws itself.

## What it does

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/router-dark.png">
  <img src="docs/images/router-light.png" alt="The page of a router: the traffic of a day with its total and peak, the load of the processor, memory and disk, and the ports with traffic">
</picture>

| You can | How |
| --- | --- |
| See the traffic | Download and upload now, and graphs of a day, a week, a month and a year |
| Know how much it was | The data of each period, and its peak |
| See the load | Processor, memory and disk |
| See which ports are in use | Every port, with the one that leads to the internet |
| Have the past at once | The router keeps its own history, also while Open Home is off |

"Now" is the mean of the last five minutes, the finest that RouterOS keeps. Totals are read from a picture and are right to a few percent.

### On a dashboard

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/widgets-dark.png">
  <img src="docs/images/widgets-light.png" alt="The widgets of Open MikroTik: download, the state of the router, the speed now, the data and the graph of a day, the load, the ports, and a large one with everything">
</picture>

## Getting started

The plugin will be in the catalog of Open Home after its first release. Until then, build the package. It needs [Docker](https://docs.docker.com/get-docker/).

```bash
git clone https://github.com/ossa-org/open-mikrotik.git
cd open-mikrotik
docker buildx build --output type=local,dest=package .
```

1. In Open Home, open **Settings, Plugins** and drop the file from `package` there.
2. Turn on the graphs in the router, as below.
3. Open the page of Open MikroTik and pick the router, or type its address.

### The graphs of the router

RouterOS draws them only when it is told to. Sign in to the router once and open **Tools, Graphing**:

1. In **Interface Rules**, add a rule for all interfaces.
2. In **Resource Rules**, add a rule.
3. In **Allow Address** of both, put your home network.

The same in its terminal, with your own network in place of this one:

```routeros
/tool/graphing/interface/add interface=all allow-address=192.168.88.0/24
/tool/graphing/resource/add allow-address=192.168.88.0/24
```

> [!IMPORTANT]
> Everybody in the allowed network can then open the graphs without a password. RouterOS allows every address until you change it, so do not leave that field empty.

The web page of the router, `www` in **IP, Services**, has to be on, and **Store Every** stays at five minutes. The [manual of RouterOS](https://manual.mikrotik.com/docs/diagnostics-monitoring-and-troubleshooting/graphing/) tells the rest.

## Contributing

Contributions are welcome. This opens the page with a made-up router on `http://127.0.0.1:1460`:

```bash
cargo run -p open-mikrotik-plugin --example workbench
```

| Document | What it is for |
| --- | --- |
| [CONTRIBUTING.md](CONTRIBUTING.md) | How to report, change and review something |
| [ARCHITECTURE.md](ARCHITECTURE.md) | Crates, flows, where data lives |
| [AGENTS.md](AGENTS.md) | Rules for people and agents changing the repo |
| [docs/decisions/](docs/decisions/README.md) | Decisions that are hard to reverse |
| [MAINTAINERS.md](MAINTAINERS.md) | Who looks after what, and how decisions are made |
| [SECURITY.md](SECURITY.md) | How to report a vulnerability |
| [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) | How people treat each other here |

## Related projects

| Project | What it is |
| --- | --- |
| [Open Home](https://github.com/ossa-org/open-home) | The portal this plugin is for |
| [Open Home SDK](https://github.com/ossa-org/open-home-sdk) | What a plugin is built with |
| [Open Robot](https://github.com/ossa-org/open-robot) | Roomba and Braava robots, as a desktop app and as a plugin |
| [Open Klarta](https://github.com/ossa-org/open-klarta) | Klarta humidifiers, not ready yet |
| [Open Hue](https://github.com/ossa-org/open-hue) | Philips Hue lights behind a bridge |
| [Open Weather](https://github.com/ossa-org/open-weather) | The weather, the air and warnings |

## License

Open MikroTik is a project of [OSSA](https://github.com/ossa-org), Open Source Software Anything.

Licensed under either of

- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/license/mit>)
- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)

at your option. SPDX: `MIT OR Apache-2.0`.

The packages it is built from keep their own licences. [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt) lists them with their texts.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

### Trademarks

Open MikroTik is an independent project. It is not made, endorsed or supported by MikroTik. MikroTik and RouterOS are names of MikroTik and are used here only to say which devices the plugin is for.
