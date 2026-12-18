# tom

_Generated from the configuration as of 2026-09-21 14:13 UTC, `0123abc`._

|                          |                                           |
|--------------------------|-------------------------------------------|
| Location                 | home                                      |
| Platform                 | `x86_64-linux`                            |
| State version            | `24.05`                                   |
| Users                    | admin                                     |
| System packages          | 125                                       |
| Firewall                 | [1 finding](./firewall.html#firewall-tom) |
| Default gateway          | `192.168.1.1` via `eth0`                  |
| Repo-configured services | 3                                         |

**Interfaces:**

| Interface    | Kind     | Addresses         | Over |
|--------------|----------|-------------------|------|
| `eth0`       | physical | `192.168.1.20/24` | —    |
| `tailscale0` | mesh     | —                 | —    |

**Services:**

- **grafana** — `modules/monitoring.nix`
- **openssh** — `modules/common.nix`
- **tailscale** — `hosts/tom/default.nix`

**Topology:**

<div class="d2 d2-light">{{#include topology-tom-light.svg}}</div>
<div class="d2 d2-dark">{{#include topology-tom-dark.svg}}</div>

**Modules:**

<div class="d2 d2-light">{{#include modules-tom-light.svg}}</div>
<div class="d2 d2-dark">{{#include modules-tom-dark.svg}}</div>
