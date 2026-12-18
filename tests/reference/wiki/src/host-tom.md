# tom

_Generated from the configuration as of 2026-09-21 14:13 UTC, `0123abc`._

<div class="tiles">
<div class="tile"><span>Services</span><b>3</b></div>
<div class="tile"><span>Packages</span><b>125</b></div>
<a class="tile" href="./firewall.html#firewall-tom"><span>Findings</span><b>1</b></a>
</div>

|                 |                          |
|-----------------|--------------------------|
| Location        | home                     |
| Platform        | `x86_64-linux`           |
| State version   | `24.05`                  |
| Users           | admin                    |
| Default gateway | `192.168.1.1` via `eth0` |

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
