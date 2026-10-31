# 🔍 Architecture audit — DATA.NETWORK (2026-10-30)

Audited against the APK.audio multi-repo architecture standard: coupling, boundaries, duplication, contracts.
← [Audits](INDEX.md) · Improvements: [🛣Roadmap/IMPROVEMENTS.md](../%F0%9F%9B%A3Roadmap/IMPROVEMENTS.md)

## Bounded context
Describes what is on the far end of a network interface (router, switch, Wi-Fi port) before anything confirms it: 4 AES70-shaped `OcaBin` manifests plus a ~140-line Rust reader crate (`apkaudio-plugin-modules-network`). Data, not a container. Sampled: every non-doc tracked file (9) and topic usage across `PODS/`.

## Context map
| Talks to | How (topic / endpoint / file / import) | Relationship |
|---|---|---|
| DISCOVERY.Engine workspace | reached through the engine's `SRC/members/DATA.NETWORK` link; engine `[patch]` resolves `apkaudio-ocabin` | member by the engine's choice; this crate builds alone |
| NODE.BareMetal `contracts/rust` | path dependency (declared, unused) | Conformist by relative path |
| DISCOVERY.Engine / NODE.BareMetal / DATABUS.Broker.MQTT images | `COPY PODS/POD.THICK/DATA/DATA.NETWORK/SRC` | Supplier of baked files |
| WEB.OsApi `discovery_sweep.py` | publishes `APK.audio/System/BareMetal/NETWORK/{node}/announce` (`CANDIDATE_TOPIC`, line 439) — the same topic `SRC/NETWORK.json` declares | Published Language, spelled in both repos |
| DATA.ESP32 | identical reader crate | duplicated, not shared |

## Scorecard
| Category | Score (0–3) | Finding |
|---|---|---|
| Coupling & Cohesion | 3 | Standalone: no workspace key, no `../` path; `apkaudio-ocabin` by rev of DATA.ESP32, contracts by SDK tag. |
| Boundary Integrity | 3 | The announce payload is described in the manifest (`payload.fields`), and the manifests say which topic is live. |
| Duplication Control | 3 | Shared reader; the announce topic is the contract builder's output, tested here (OsApi side by handoff). |
| Testing & Contracts | 3 | Tests pin topic = `topics::baremetal`, binding, and table ⊆ payload; row keys measured equal to the publisher's. |
| Change management | 2 | Crate 0.2.0, `schema_version: 1`; no tags (needs owner). |
Score key: 3 meets the standard · 2 minor gaps · 1 significant gaps · 0 absent / violated.

## Findings
1. **Good — the reader enforces the contract.** `apkaudio-ocabin` checks shape, `schema_version`, `phase`, contract-built root and contract grammar, unique topics and layout; `build.rs` compiles the JSON in.
2. **Good — matches a live publisher.** `…/NETWORK/{node}/announce` is published by `WEB.OsApi/SRC/discovery_sweep.py` with `confirmed: false` rows; `NETWORK.json` now says so (`phase: live`, `implemented_by`, `payload`).
3. **Needs owner: push DATA.ESP32 and tag.** Standalone form landed (a06c158; engine 464b00d). A clone of this repo alone fetches `apkaudio-ocabin` at DATA.ESP32 rev 194ab9d, which needs that repo pushed; tags are the owner's.
