# Security

## Reporting a vulnerability

Use [private vulnerability reporting](https://github.com/ossa-org/open-mikrotik/security/advisories/new). Do not open an issue or a pull request for it.

Say what an attacker can do, what they need for it, and how to repeat it. Do not send a backup or the traffic of your home.

You get an answer within a week. A fix is published together with an advisory that names you, unless you prefer not to be named.

## Supported versions

Only the newest version and `main` get fixes.

## What matters most

- Anything that makes the plugin ask a host outside the home network
- Anything that changes something in a router
- A person who sees a router they have no right to, or changes one
- An answer of a router that does more than show wrong numbers

The addresses of the routers are stored in the documents of Open Home, and its backups contain them. That is known and described in [ARCHITECTURE.md](ARCHITECTURE.md#data-stores). The graphs of a router are open to every address that its Allow Address names, with or without this plugin. Weaknesses of RouterOS belong to MikroTik.
