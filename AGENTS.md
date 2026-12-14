# Open MikroTik

Open MikroTik is a plugin of [Open Home](https://github.com/ossa-org/open-home) that shows the traffic, the ports and the load of a MikroTik router. The map of the system is [ARCHITECTURE.md](ARCHITECTURE.md). What a plugin can do is in the [Open Home SDK](https://github.com/ossa-org/open-home-sdk).

## Map

Nested `AGENTS.md` files hold area rules and the closest one wins. This repo has none.

| Path | What | Stack | Skill | Risk |
| --- | --- | --- | --- | --- |
| `crates/domain` | Routers, interfaces, graphs and what is worked out from them | Rust | | |
| `crates/app` | Routers kept up to date, behind ports | Rust | | concurrency |
| `crates/infrastructure` | Finding a router, reading its pages and pictures, documents | Rust | | input |
| `crates/plugin` | Things and widgets of Open Home, the requests of the page | Rust | | auth, input |
| `crates/pretend` | A made-up router for tests and the workbench. Not shipped | Rust | | |
| `web` | The page, the widgets, the icon and the languages | JavaScript | | screen |
| `e2e` | The plugin in a real Open Home | TypeScript | | |

## Commands

```bash
cargo run -p open-mikrotik-plugin --example workbench
cargo run -p open-mikrotik-infrastructure --example look
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo llvm-cov --workspace --fail-under-lines 92
pnpm install
pnpm licenses:check
pnpm test:e2e
docker buildx build --output type=local,dest=package .
```

The workbench is the page with a made-up router and no portal. `empty` at the end starts it without a router. `look` finds a real router in the home and reads it once. The test command is the gate for a change, and `pnpm licenses:check` for a changed dependency. The last command builds the package for Open Home.

## Rules

**Ask for no account.** A router is read from its public graphs and nothing else. [Graphs without an account](docs/decisions/graphs-without-an-account.md).

**Change nothing in a router.** Every request is a `GET` of a page or a picture under `/graphs/`, or of the front page to tell what the device is.

**Stay in the home network.** An address goes through `Router::parse_address`, which refuses public ones and names. No proxy and no redirect is followed.

**Read every picture as if a stranger drew it.** The size of an answer and of a picture has a limit, and one that makes no sense is an error, never a panic.

**Keep the peaks.** What a picture shows is corrected with the numbers the router writes beside it. A thinned graph keeps the highest value of each group.

**Say how old a number is.** "Now" is the mean of the last five minutes, because the router keeps nothing finer.

**Keep the hexagon.** `crates/domain` and `crates/app` do not depend on HTTP, a database or Open Home.

**Check who asks.** Every route of the view takes a `Person`. What changes a router or looks around the network needs the right to manage the plugin.

**Keep the page without a build.** `web` is plain modules, addresses are relative, and there are no cookies and no `localStorage`.

**Keep the interface grey and symmetric.** Colors are the variables of Open Home. Only the words of a status have one. A control on the left has one on the right.

**Start a widget with a drawing.** A new widget or a new look of one is agreed on as a picture in an issue, then built.

**Write titles in English.** A file in `web/languages` holds the words of each other language, with the English text as the key. A test compares the files. The words of RouterOS, such as Tools and Graphing, stay as they are in the router.

**Name the same version in `Cargo.toml` and `open-home.json`.** A test compares them, and the release compares the tag.

**Do not comment code.** Documentation comments on functions, types and modules are fine. Enum variants, fields, and lines inside a body get none.

**Test what broke.** A fix comes with a test that fails without it. Tests talk to `crates/pretend`, never to a real router.

## Boundaries

Do not read the documents of the plugin or a backup into a chat, a log or a commit. Do not put the traffic of a real home into a test, a picture or a commit: it shows when people are there. Do not force-push `main`.

## Git

Commit only when the person asks. Use a conventional commit subject. The path of a change from issue to merge is [CONTRIBUTING.md](CONTRIBUTING.md).
