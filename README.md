# DATA.NETWORK

**Read:** [Manual](Documentation/%F0%9F%A7%A9Manual%20and%20Artifacts/MANUAL.md) · [Contracts](Documentation/%F0%9F%A4%9DStandards%20and%20Protocols/CONTRACTS.md) · [Character](Documentation/%F0%9F%8F%9BPhilosophy/CHARACTER.md) · [Ideas](Documentation/%F0%9F%92%A1Notes%20and%20Ideas/DEVELOPMENT-IDEAS.md)

**Wiki:** [Documentation/README.md](Documentation/README.md) — principles, architecture, delivery.

The network module description — what is on the far end of an interface (router, switch, Wi-Fi port) before anything has confirmed what it is, written as AES70-shaped frames.

| | |
|---|---|
| **Recipe** | none — data, not a container: other stacks read it or copy it in |
| **Source** | `SRC/` (this repository — https://github.com/LikeDotAudio/APK.plugin.modules.NETWORK.git) |
| **Manifests** | `SRC/NETWORK.json` and one per kind: `SRC/ROUTER/ROUTER.json`, `SRC/SWITCH/SWITCH.json`, `SRC/WIFI PORT/WIFI PORT.json` — `NETWORK.json` is `"phase": "live"` (published by WEB.OsApi `discovery_sweep.py`), the three kinds `planned` |
| **Crate** | `apkaudio-plugin-modules-network` (`SRC/Cargo.toml`, `SRC/build.rs`, `SRC/src/`) names the tree (`TREE`: target `NETWORK`, placeholder `{node}`) and calls the shared OcaBin reader **`apkaudio-ocabin`** (DATA.ESP32 `SRC/ocabin`): every manifest is a single `OcaBin` named after its file with `schema_version: 1` and a `phase`, its topics under the contract-built root and in the contract's `bareMetal/NETWORK` grammar, none shared, one JSON per folder. Its own tests pin the live `announce` contract: the topic equals `topics::baremetal("NETWORK", [<id>, "announce"])` and the row's fields are described in `NETWORK.json` `payload.fields` (WEB.OsApi tests its publisher against the same file). The binary prints `path  phase  topic  interface` |
| **Used by** | the crate is a member of the `DISCOVERY.Engine/SRC` workspace, so every image that builds that workspace copies `SRC/` in (`DISCOVERY.Engine`, `NODE.BareMetal`, NMOS facade Dockerfiles). The crate is the manifests' only reader (compiled in, not opened by path) |

Was `APK:BareMetal/PLUGINS/PLUGIN:modules:NETWORK`.

## Build and check

```bash
cd ../../DISCOVERY.Engine/SRC
cargo test -p apkaudio-plugin-modules-network     # every manifest + the announce contract
cargo run -q -p apkaudio-plugin-modules-network   # the catalogue: path, topic, interface
```

## Philosophy

- **Data, not a container.** No `Docker/`, nothing runs; images copy `SRC/` in because the crate is a workspace member (`DISCOVERY.Engine/SRC/Cargo.toml`, `members`).
- **Unconfirmed until proven.** The root frame describes what sits on an interface *before* anything has confirmed it (`SRC/NETWORK.json`, `description`) — identity comes from discovery, not from this file.
- **One folder per thing**, each JSON named after its folder, in the same `OcaBin` / `OcaBlock` shape as `DATA.ESP32`.

Plans for this repo live in the house roadmap, `Documentation/🛣Roadmap/roadmap.htm` in APK.audio.

---

*© 2026 — Written & Maintained by Anthony P. Kuzub. MIT Licence.*

<!-- wiki:smoke -->
**Smoke test** — ✅ PASS 1/1 since 2026-10-30 12:51 EDT — [results](Documentation/%F0%9F%A7%A9Manual%20and%20Artifacts/SMOKE.md)
<!-- /wiki:smoke -->
