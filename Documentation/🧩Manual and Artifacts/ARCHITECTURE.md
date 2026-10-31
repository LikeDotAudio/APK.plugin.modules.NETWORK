# Architecture — DATA.NETWORK

← [Wiki home](../README.md)

Four AES70-shaped frames describing what may be on the far end of an interface, plus the crate that reads them.

```
SRC/NETWORK.json                 the module (one OcaBin)
SRC/ROUTER/ROUTER.json           a router
SRC/SWITCH/SWITCH.json           a switch
SRC/WIFI PORT/WIFI PORT.json     a Wi-Fi port
SRC/Cargo.toml, build.rs, src/   apkaudio-plugin-modules-network — names the tree, calls apkaudio-ocabin (DATA.ESP32 SRC/ocabin)
```

Each file is `{ "<Name>": { "type": "OcaBin", "schema_version": 1, "phase": "planned"|"live", "blocks": { "<Block>": { "type": "OcaBlock", "fields": {…} } } } }`, fields carrying widget type and AES70 class as in `DATA.ESP32`. Read them directly; check with `python3 -m json.tool` on each file.

## The announce contract (the one live topic)

`APK.audio/System/BareMetal/NETWORK/{node}/announce`, retained, one JSON row per physical interface, published by
WEB.OsApi (`discovery_sweep.py` `_publish_candidates`, rows from `network_candidates.candidates()`, topic
`os_topics.CANDIDATE_TOPIC`). `NETWORK.json` declares it: `phase: live`, `implemented_by`, and `payload`
(`retained`, `fields`: `id` = the `{node}` segment `<interface>-<MAC>`, `hello`, `interface`, `kind`, `module`,
`candidate_for`, `evidence`, `confirmed` (always false), `mac`, `speed`, `local`, `state`, `carrier`, `driver`,
`announced_at`). The `Candidates` table's headers are payload fields (was `node`/`last_seen`, which no row carried).

One spelling, checked from both sides: this crate's tests assert the topic is the contract builder's output
(`topics::baremetal("NETWORK", [id, "announce"])`), that a published topic binds back to `NETWORK.json`, and that
the table only shows declared fields; WEB.OsApi is asked (handoff) to test `CANDIDATE_TOPIC` and its row keys
against this file. On 2026-10-30 the row keys `network_candidates.py` builds were compared to `payload.fields`:
identical set.

## Reader and dependencies

`build.rs` is one call (`apkaudio_ocabin::build::compile_manifests`). Today the crate is a DISCOVERY.Engine member
(`workspace = …`) and takes `apkaudio-ocabin` by `path = "../../DATA.ESP32/SRC/ocabin"` (both trees are copied
into every image that builds the workspace). Its standalone form — no workspace key, `apkaudio-ocabin` by
`git = APK.plugin.modules.ESP32, rev`, reached through the engine's `SRC/members/DATA.NETWORK` link and a
`[patch]` entry — is staged as `fix/P06-data-standalone.patch` for the coordinator to apply together with
`W02-members.sh --data`, so the engine workspace never breaks halfway.

