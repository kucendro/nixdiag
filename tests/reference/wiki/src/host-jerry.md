# jerry

_Generated from the configuration as of 2026-09-21 14:13 UTC, `0123abc`._

|                          |                                               |
|--------------------------|-----------------------------------------------|
| Location                 | home                                          |
| Platform                 | `x86_64-linux`                                |
| State version            | `24.05`                                       |
| Users                    | admin                                         |
| System packages          | 126                                           |
| Firewall                 | [no findings](./firewall.html#firewall-jerry) |
| Default gateway          | `192.168.1.1` via `eth0`                      |
| Repo-configured services | 4                                             |

**Interfaces:**

| Interface    | Kind     | Addresses         | Over   |
|--------------|----------|-------------------|--------|
| `eth0`       | physical | `192.168.1.10/24` | —      |
| `iot`        | vlan 20  | `192.168.20.1/24` | `eth0` |
| `tailscale0` | mesh     | —                 | —      |

**Services:**

- **headscale** — `modules/mesh.nix`
- **nginx** — `modules/web.nix`
- **openssh** — `modules/common.nix`
- **tailscale** — `hosts/jerry/default.nix`

**Topology:**

<div class="d2 d2-light">{{#include topology-jerry-light.svg}}</div>
<div class="d2 d2-dark">{{#include topology-jerry-dark.svg}}</div>

**Modules:**

<div class="d2 d2-light">{{#include modules-jerry-light.svg}}</div>
<div class="d2 d2-dark">{{#include modules-jerry-dark.svg}}</div>
