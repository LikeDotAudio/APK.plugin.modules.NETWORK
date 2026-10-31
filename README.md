# DATA.NETWORK

**Wiki:** [Documentation/README.md](Documentation/README.md) — principles, architecture, delivery.

The network module description — what is on the far end of an interface (router, switch, Wi-Fi port) before anything has confirmed what it is, written as AES70-shaped frames.

| | |
|---|---|
| **Recipe** | none — data, not a container: other stacks read it or copy it in |
| **Source** | `SRC/` (this repository — https://github.com/LikeDotAudio/APK.plugin.modules.NETWORK.git) |
| **Manifests** | `SRC/NETWORK.json` and one per kind: `SRC/ROUTER/ROUTER.json`, `SRC/SWITCH/SWITCH.json`, `SRC/WIFI PORT/WIFI PORT.json` — 4 files |
| **Crate** | `apkaudio-plugin-modules-network` (`SRC/Cargo.toml`, `SRC/build.rs`, `SRC/src/lib.rs`, `SRC/src/main.rs`) — the manifests' reader: `build.rs` compiles every `SRC/**/*.json` in, `read()` parses each and refuses one that is not a single `OcaBin` named after its file, has no `Identity.topic` under the node root, declares a topic the contract does not parse as `bareMetal` for target `NETWORK` (`apkaudio_contracts::topics`, `in_contract`), reuses another's topic, or declares a widget topic outside its own; the binary prints `path  topic  interface` per manifest |
| **Used by** | the crate is a member of the `DISCOVERY.Engine/SRC` workspace, so every image that builds that workspace copies `SRC/` in (`DISCOVERY.Engine`, `NODE.BareMetal`, `DATABUS.Broker.MQTT` Dockerfiles). The crate is the manifests' only reader (compiled in, not opened by path) |

Was `APK:BareMetal/PLUGINS/PLUGIN:modules:NETWORK`.

## Build and check

```bash
cd ../../DISCOVERY.Engine/SRC
cargo test -p apkaudio-plugin-modules-network     # reads all 4, 4 tests, 2026-10-30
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
