# tom

_Generated from the configuration as of 2026-09-21 14:13 UTC, `0123abc`._

<div class="tiles">
<div class="tile"><span>Services</span><b>3</b></div>
<div class="tile"><span>Packages</span><b>125</b></div>
<a class="tile" href="./host-tom.html#firewall"><span>Findings</span><b>1</b></a>
</div>

|                 |                          |
|-----------------|--------------------------|
| Location        | home                     |
| Platform        | `x86_64-linux`           |
| State version   | `24.05`                  |
| Users           | admin                    |
| Default gateway | `192.168.1.1` via `eth0` |

## Interfaces

| Interface    | Kind     | Addresses         | Over |
|--------------|----------|-------------------|------|
| `eth0`       | physical | `192.168.1.20/24` | —    |
| `tailscale0` | mesh     | —                 | —    |

## Services

- **grafana** — `modules/monitoring.nix`
- **openssh** — `modules/common.nix`
- **tailscale** — `hosts/tom/default.nix`

## Firewall {#firewall}

| Interface       | TCP         | UDP        |
|-----------------|-------------|------------|
| every interface | `22`, `443` | —          |
| `tailscale0`    | `3000`      | —          |
| `lo` (trusted)  | every port  | every port |

**Findings:**

- `443/tcp` is open on every interface, but nothing here uses it

## Topology

<div class="d2 d2-light">{{#include topology-tom-light.svg}}</div>
<div class="d2 d2-dark">{{#include topology-tom-dark.svg}}</div>

## Modules

<div class="d2 d2-light">{{#include modules-tom-light.svg}}</div>
<div class="d2 d2-dark">{{#include modules-tom-dark.svg}}</div>
