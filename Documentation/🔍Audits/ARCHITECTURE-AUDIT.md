# 🔍 Architecture audit — DATA.NETWORK (2026-10-30)

Audited against the APK.audio multi-repo architecture standard: coupling, boundaries, duplication, contracts.
← [Audits](INDEX.md) · Improvements: [🛣Roadmap/IMPROVEMENTS.md](../%F0%9F%9B%A3Roadmap/IMPROVEMENTS.md)

## Bounded context
Describes what is on the far end of a network interface (router, switch, Wi-Fi port) before anything confirms it: 4 AES70-shaped `OcaBin` manifests plus a ~140-line Rust reader crate (`apkaudio-plugin-modules-network`). Data, not a container. Sampled: every non-doc tracked file (9) and topic usage across `PODS/`.

## Context map
| Talks to | How (topic / endpoint / file / import) | Relationship |
|---|---|---|
| DISCOVERY.Engine workspace | `SRC/Cargo.toml` `workspace = "../../../DISCOVERY.Engine/SRC"`; member there | Shared Kernel by relative path |
| NODE.BareMetal `contracts/rust` | path dependency (declared, unused) | Conformist by relative path |
| DISCOVERY.Engine / NODE.BareMetal / DATABUS.Broker.MQTT images | `COPY PODS/POD.THICK/DATA/DATA.NETWORK/SRC` | Supplier of baked files |
| WEB.OsApi `discovery_sweep.py` | publishes `APK.audio/System/BareMetal/NETWORK/{node}/announce` (`CANDIDATE_TOPIC`, line 439) — the same topic `SRC/NETWORK.json` declares | Published Language, spelled in both repos |
| DATA.ESP32 | identical reader crate | duplicated, not shared |

## Scorecard
| Category | Score (0–3) | Finding |
|---|---|---|
| Coupling & Cohesion | 2 | No contracts path dependency any more (SDK tag); still an engine member by `workspace =` and takes `apkaudio-ocabin` by `../../DATA.ESP32/SRC/ocabin` until the staged standalone patch is applied. |
| Boundary Integrity | 3 | The announce payload is described in the manifest (`payload.fields`), and the manifests say which topic is live. |
| Duplication Control | 3 | Shared reader; the announce topic is the contract builder's output, tested here (OsApi side by handoff). |
| Testing & Contracts | 3 | Tests pin topic = `topics::baremetal`, binding, and table ⊆ payload; row keys measured equal to the publisher's. |
| Change management | 2 | Crate 0.2.0, `schema_version: 1`; no tags (needs owner). |
Score key: 3 meets the standard · 2 minor gaps · 1 significant gaps · 0 absent / violated.

## Findings
1. **Good — the reader enforces the contract.** `apkaudio-ocabin` checks shape, `schema_version`, `phase`, contract-built root and contract grammar, unique topics and layout; `build.rs` compiles the JSON in.
2. **Good — matches a live publisher.** `…/NETWORK/{node}/announce` is published by `WEB.OsApi/SRC/discovery_sweep.py` with `confirmed: false` rows; `NETWORK.json` now says so (`phase: live`, `implemented_by`, `payload`).
3. **Waiting on DISCOVERY.Engine — standalone conversion.** `workspace = "../../../DISCOVERY.Engine/SRC"` and the `../../DATA.ESP32/SRC/ocabin` path stay until the coordinator applies `fix/P06-data-standalone.patch` with `W02-members.sh --data` and the engine `[patch]` for `apkaudio-ocabin` (handoff filed). Tags: needs owner.
