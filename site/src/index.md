# nixdiag

Static infrastructure docs from any Nix flake: topology, module tree, flake
inputs and an mdBook wiki from `nixosConfigurations` and
`darwinConfigurations`.

```sh
nix run github:kucendro/nixdiag
```

Topology comes from the NixOS module system. Adapters read the options you
already set, `nixdiag.*` options override them.

![Data-flow topology](./topology.svg)

![Module tree](./modules.svg)

Both are the two-host fixture, the [live demo](./demo.md).

## What you get

| File | Contents |
|---|---|
| `topology.d2`, `topology.svg` | fleet overview: hosts as tables of units and ports, ingress from Internet, LAN and mesh, flows between hosts |
| `overlay.d2`, `overlay.svg` | every mesh: members, the routes and exit nodes they carry, the control server |
| `networks.d2`, `networks.svg` | L3: every network, derived from interface addresses or declared, the hosts on it by interface and address, default gateways |
| `topology-<host>.d2`, `topology-<host>.svg` | per host: its units, local flows, and the hosts it talks to |
| `modules-<host>.d2`, `modules-<host>.svg` | per host: entry file to the modules it imports, each listing its units |
| `inputs.d2`, `inputs.svg` | flake input graph; `follows` edges dashed |
| `theme.d2` | classes and palette every `.d2` imports |
| `wiki/book.toml`, `wiki/d2.css`, `wiki/d2.js` | the book: diagrams fit the page, ⤢ opens one to pan and zoom |
| `wiki/src/index.md` | a stub for your own overview, replaced by `indexPage` |
| `wiki/src/architecture.md` | topology diagram, networks board, overlay board |
| `wiki/src/hosts.md` | fleet counts as tiles, each linking to its page, then one row per host |
| `wiki/src/host-<host>.md` | one host: its counts as tiles, location, platform, users, default gateway, interfaces, services and their files, firewall rules and findings when the firewall page is on, closure treemap and largest paths when closures are measured, topology, module tree |
| `wiki/src/services.md` | services every host runs on one line, then a grid of the rest against the hosts running them, then what each service is for |
| `wiki/src/endpoints.md` | one table per reach (public, VPN, LAN): host, service and every address it answers on, a shared parent domain written once |
| `wiki/src/firewall.md` | opt-in: one grid across hosts of firewalls left off, open ports nothing uses and trusted interfaces, then ports closed where a service needs them |
| `wiki/src/inputs.md`, `inputs-timeline.svg` | counts as tiles, duplicated sources with the `follows` that fixes each, how many days each input trails the newest, the input graph, then every input with its rev and lock date folded away |
| `wiki/src/closures.md`, `closures.svg`, `store-paths.svg` | opt-in: fleet sharing as tiles, closure size and store paths per host as stacked bars, declared packages beside the paths they pull in |

## Next

- [Quickstart](./quickstart.md)
- [Topology](./topology.md): adapters, `nixdiag.*` options, overrides
- [Build and serve](./build.md): `mkDocs`, the nginx module
- [CLI](./cli.md): flags
