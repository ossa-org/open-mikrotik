<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/banner-dark.svg">
  <img src="docs/images/banner-light.svg" width="100%" alt="Open MikroTik. Your router in numbers, next to the things in your home. A router, a gauge, a laptop and Open Home connect to the Open MikroTik mark, a network socket whose contacts are the bars of a chart.">
</picture>

A plugin of [Open Home](https://github.com/ossa-org/open-home).

</div>

## Status

Open MikroTik is at its very start. This repository has no code and no release yet, so there is nothing to install.

## What it is for

[Open Home](https://github.com/ossa-org/open-home) is a portal for the things in your home that runs on your own machine. Open MikroTik is meant to bring the metrics of a MikroTik router into it, so that they can stand on a dashboard beside everything else.

## Metrics

None of these is built yet. The [REST API of RouterOS](https://manual.mikrotik.com/docs/developer-guides/rest-api/) answers with them on your own network:

| Metric | Where RouterOS keeps it |
| --- | --- |
| Processor load, free memory, uptime | `/system/resource` |
| Traffic in and out of each interface | `/interface/monitor-traffic` |

Reading them does not take an account that can change the router. A group with the policies `read`, `api` and `rest-api` is enough.

## Related projects

| Project | What it is |
| --- | --- |
| [Open Home](https://github.com/ossa-org/open-home) | The portal this plugin is for |
| [Open Home SDK](https://github.com/ossa-org/open-home-sdk) | What a plugin is built with |
| [Open Weather](https://github.com/ossa-org/open-weather) | A plugin for the weather, also at its start |
| [Open Klarta](https://github.com/ossa-org/open-klarta) | A plugin for Klarta humidifiers and air purifiers, also at its start |
| [Open Robot](https://github.com/ossa-org/open-robot) | Roomba and Braava robots, as a desktop app and as a plugin |

## Trademarks

Open MikroTik is an independent project. It is not made, endorsed or supported by MikroTik. MikroTik and RouterOS are names of MikroTik and are used here only to say which devices the plugin is for.

Open MikroTik is a project of [OSSA](https://github.com/ossa-org), Open Source Software Anything.
