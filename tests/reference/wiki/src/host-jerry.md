# jerry

_Generated from the configuration as of 2026-09-21 14:13 UTC, `0123abc`._

<div class="tiles">
<div class="tile"><span>Services</span><b>4</b></div>
<div class="tile"><span>Packages</span><b>126</b></div>
<a class="tile" href="./host-jerry.html#firewall"><span>Findings</span><b>0</b></a>
</div>

|                 |                          |
|-----------------|--------------------------|
| Location        | home                     |
| Platform        | `x86_64-linux`           |
| State version   | `24.05`                  |
| Users           | admin                    |
| Default gateway | `192.168.1.1` via `eth0` |

## Interfaces

| Interface    | Kind     | Addresses         | Over   |
|--------------|----------|-------------------|--------|
| `eth0`       | physical | `192.168.1.10/24` | —      |
| `iot`        | vlan 20  | `192.168.20.1/24` | `eth0` |
| `tailscale0` | mesh     | —                 | —      |

## Services

- **headscale** — `modules/mesh.nix`
- **nginx** — `modules/web.nix`
- **openssh** — `modules/common.nix`
- **tailscale** — `hosts/jerry/default.nix`

## Firewall {#firewall}

| Interface       | TCP         | UDP        |
|-----------------|-------------|------------|
| every interface | `22`, `443` | —          |
| `lo` (trusted)  | every port  | every port |

No findings

## Topology

<div class="d2 d2-light">{{#include topology-jerry-light.svg}}</div>
<div class="d2 d2-dark">{{#include topology-jerry-dark.svg}}</div>

## Modules

<div class="d2 d2-light">{{#include modules-jerry-light.svg}}</div>
<div class="d2 d2-dark">{{#include modules-jerry-dark.svg}}</div>
