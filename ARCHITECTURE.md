# Open MikroTik

Open MikroTik reads the graphs that a MikroTik router draws about itself. Every router is a thing of Open Home. The portal starts the plugin as a process of its own and talks to it over the bus of the [Open Home SDK](https://github.com/ossa-org/open-home-sdk).

## Shape

```mermaid
flowchart LR
  page["Page and widgets in web"] --> plugin["crates/plugin"]
  portal["Open Home"] --> plugin
  plugin --> app["crates/app"]
  app --> domain["crates/domain"]
  infra["crates/infrastructure"] --> app
  plugin --> infra
  infra --> router["Graphs of the router"]
  infra --> documents["Documents in Open Home"]
```

`crates/domain` has no I/O. `crates/app` decides what is read and when, behind three ports: routers, store and clock. `crates/infrastructure` implements them. `crates/plugin` wires it together and is the only one that knows Open Home.

## Codemap

| Path | Holds |
| --- | --- |
| `crates/domain` | Routers and their interfaces, the four periods, graphs with their peaks and totals, the load |
| `crates/app` | `Routers`, each with its last answers; the ports and their fakes |
| `crates/infrastructure` | `page` reads the text, `picture` the line, `router` asks, `discovery` looks around, `store` keeps the documents |
| `crates/plugin` | Things with their properties and widgets, the requests of the page |
| `crates/pretend` | A router with made-up traffic that draws the same pages and pictures |
| `web/page.js` | The page: the list of routers, one router, its settings |
| `web/setup.js` | Finding and adding a router, and what to turn on in it |
| `web/faces.js` | The widgets. The page of a router is made of the same ones |
| `web/words.js` | Speeds, amounts, times and the names of ports |
| `web/kit.js` | Words, elements, requests and icons |

## Flows

### Finding and adding a router

The plugin asks the usual addresses of routers first, and every neighbour only when none of those is one. A person picks what was found or types an address. A router that does not show its graphs is not added: the page says what to turn on in it, and tries again.

The plugin guesses which interface leads to the internet. The person can choose another one.

### Staying up to date

The router takes a sample every five minutes. The last values and the graph of the day are read every two minutes, the longer graphs every half an hour. After a failure the next try comes in thirty seconds. The last numbers stay for a quarter of an hour and then go.

### From a picture to numbers

A picture has one column for each sample. The plugin finds the floor of the plot and measures how high the green area and the blue line stand in each column. The highest one is the peak that the router wrote in the text. The others are corrected until their mean is the one the router wrote. The sum over the last 24 hours is the data of the day.

| Period | One column |
| --- | --- |
| Day | 5 minutes |
| Week | 30 minutes |
| Month | 2 hours |
| Year | 1 day |

### Rights

A person sees a router they have a right to view. Adding, changing and removing one, and looking around the network, need the right to manage the whole plugin.

## Data stores

A router is one document: its name, its address and the interface of the internet. Open Home keeps it in the database chosen for the plugin and puts it in its backups. The traffic stays in the router and in memory.

## Invariants

- A router is only read. No request carries an account, a cookie or a body.
- Only an address in a home network is asked.
- A number that the router did not send is shown as missing.
- Every request of the page passes a check of the person.
