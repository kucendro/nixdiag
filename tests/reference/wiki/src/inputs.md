# Inputs

_Generated from the configuration as of 2026-09-21 14:13 UTC, `0123abc`._

<div class="tiles">
<div class="tile"><span>Inputs</span><b>5</b></div>
<div class="tile"><span>Duplicates</span><b>1</b></div>
<div class="tile"><span>Oldest to newest</span><b>202 days</b></div>
</div>

## Duplicates

### `github:nixos/nixpkgs`

| Rev       | Pulled in by            |
|-----------|-------------------------|
| `56c02bc` | this flake              |
| `89570f2` | `stylix` (as `nixpkgs`) |

Point the extra copies at `nixpkgs`:

```nix
inputs.stylix.inputs.nixpkgs.follows = "nixpkgs";
```

## Same revision, several names

- `github:numtide/flake-utils` — `utils`, `utils_2`

## Lock age

![Days each input trails the newest](./inputs-timeline.svg)

## Graph

Dashed edges are `follows`

<div class="d2 d2-light">{{#include inputs-light.svg}}</div>
<div class="d2 d2-dark">{{#include inputs-dark.svg}}</div>

<details>
<summary>All inputs, oldest first</summary>

| Input       | Source                       | Rev       | Locked     |
|-------------|------------------------------|-----------|------------|
| `utils`     | `github:numtide/flake-utils` | `11707dc` | 2026-02-02 |
| `utils_2`   | `github:numtide/flake-utils` | `11707dc` | 2026-02-02 |
| `nixpkgs_2` | `github:NixOS/nixpkgs`       | `89570f2` | 2026-05-28 |
| `stylix`    | `github:danth/stylix`        | `a1b2c3d` | 2026-07-25 |
| `nixpkgs`   | `github:nixos/nixpkgs`       | `56c02bc` | 2026-08-23 |

</details>
