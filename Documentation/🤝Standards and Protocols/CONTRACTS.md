# Contracts — DATA.NETWORK

← [Wiki home](../README.md)

## MQTT

| Topic | Retained | Publisher | Phase |
|---|---|---|---|
| `APK.audio/System/BareMetal/NETWORK/{node}/announce` | yes | WEB.OsApi `discovery_sweep.py` `_publish_candidates` | live |
| `APK.audio/System/BareMetal/NETWORK/{node}/router` | — | none | planned |
| `APK.audio/System/BareMetal/NETWORK/{node}/switch` | — | none | planned |
| `APK.audio/System/BareMetal/NETWORK/{node}/wifi_port` | — | none | planned |

`{node}` in an announcement is `<interface>-<MAC without separators>`, or the interface name alone when there is no MAC (WEB.OsApi `network_candidates.node_id`).

## Announcement payload (JSON object, one per physical interface)

Declared in `SRC/NETWORK.json` `payload.fields`: `id`, `hello`, `interface`, `kind` (`ethernet` or `wireless`), `module` (`NETWORK/SWITCH` or `NETWORK/WIFI PORT`), `candidate_for` (list, most likely first), `evidence` (list), `confirmed` (always false), `mac`, `speed`, `local`, `state`, `carrier`, `driver`, `announced_at` (unix seconds).

`candidate_for` values (WEB.OsApi `network_candidates.CANDIDATE_FOR`): ethernet gives `switch`, `router`, `media converter`, `another host`; wireless gives `wifi port`, `router`, `access point`.

## HTTP

`GET /api/network/candidates` returns `{"candidates": [...], "count": n}` (WEB.OsApi `network_candidates.list_candidates`).

## Declared tables

| Block | In | Columns |
|---|---|---|
| `Candidates` | `NETWORK.json` | `id`, `interface`, `hello`, `candidate_for`, `evidence`, `confirmed`, `announced_at` |
| `Telemetry` | router, switch, Wi-Fi port | `node`, `key`, `value`, `unit`, `quality`, `last_seen` |

All tables are read only (`write_cvs: false`, `Add_Row: false`, `Delete_Row: false`).

## Manifest file format

The rules are those of `apkaudio-ocabin` (APK.plugin.modules.ESP32 `SRC/ocabin/src/reader.rs`): one `OcaBin` per file named after the file, `schema_version: 1`, `phase` `planned` or `live` (live needs `implemented_by`), an `Identity` topic under the contract-built root, one manifest per folder named after the folder, no stray files, no shared topic.

## Rust library `apkaudio-plugin-modules-network`

| Item | Meaning | Kept at |
|---|---|---|
| `TARGET` = `"NETWORK"`, `NODE_PLACEHOLDER` = `"{node}"` | tree constants | `SRC/src/lib.rs` |
| `ANNOUNCE_MANIFEST` = `"NETWORK.json"` | the live manifest | `SRC/src/lib.rs` |
| `TREE`, `topic_root()`, `read()` | the compiled-in tree | `SRC/src/lib.rs` |
| `announce_fields()` | field names of the announcement | `SRC/src/lib.rs` |

## Command line

`cargo run -p apkaudio-plugin-modules-network` prints `path  phase  topic  interface` per manifest and exits 1 on a broken one (`SRC/src/main.rs`).

## Shared contracts and standards

`apkaudio-contracts` tag `sdk-v2.5` (topic grammar) and `apkaudio-ocabin` tag `esp32-v2.5.0` (`SRC/Cargo.toml`). Field classes use AES70 names.
