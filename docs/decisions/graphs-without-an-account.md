# Graphs without an account

## Context

RouterOS answers about itself in three ways: its REST API, SNMP, and the graphs it draws for a browser. The API needs an account, and its password would sit in the database and the backups of Open Home. An account on a router is worth more to a thief than everything else in the home.

The graphs need no account. A person turns them on once in Tools, Graphing and says which addresses may see them. The router then keeps a day, a week, a month and a year of each interface, also while Open Home is off.

## Decision

The plugin reads the pages under `/graphs/`. The last value, the mean and the peak come from the text. The line comes from the picture: each column is one sample, the newest at the right, with incoming traffic in green and outgoing in blue. The heights are then corrected with the mean that the router wrote, and the peaks keep their own number.

The plugin cannot sign in and has no place for a password.

## Rejected

- **The REST API with an account that only reads.** It would show traffic by the second, uptime and devices. It also needs a group and a user made by hand, HTTPS set up on the router, and a secret kept outside of it.
- **SNMP.** It is one more service to turn on, its older versions send everything in the open, and it has no history. The plugin would have to ask all the time and keep the traffic of the home itself.
- **The default account.** Trying `admin` without a password on a router is what an attack does.

## Consequences

- A number is the mean of five minutes. A short burst looks lower than it was.
- The total of a day is within a few percent, because a picture has only about a hundred rows.
- There is no list of devices, no uptime, and nothing can be changed.
- The web page of the router has to be on, over HTTP, for the address of Open Home.
- A new look of the graphs in RouterOS would break the reading. The page then says that the answer makes no sense.
