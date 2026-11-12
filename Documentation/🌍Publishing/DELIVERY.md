# Delivery — DATA.NETWORK

← [Wiki home](../README.md)

No image or service of its own. `SRC/` is a `DISCOVERY.Engine/SRC` workspace member (`DISCOVERY.Engine/SRC/Cargo.toml` line 156), so it is copied into the Discovery Engine (`DISCOVERY.Engine/Docker/Dockerfile` line 64), `node-baremetal:local` (`NODE.BareMetal/Docker/Dockerfile` line 76) and broker (`DATABUS.Broker.MQTT/Docker/Dockerfile` line 64) images. The crate compiles the JSON in and reads it (`build.rs`, `src/lib.rs`); no service there consumes it.

Build check: `cd ../../DISCOVERY.Engine/SRC && cargo test -p apkaudio-plugin-modules-network` (reads and checks all 4 manifests). Smoke: `python3 .apk.scripts/smoke.py PODS/POD.THICK/DATA/DATA.NETWORK` (repo pushed) — [SMOKE.md](../%F0%9F%A7%A9Manual%20and%20Artifacts/SMOKE.md).

**Not automated:** no CI runs the reader, no live URL.

## Delivered from the 2026-10-30 audit
- **Release tag `network-v0.2.0`** — pushed 2026-10-31 with the owner's go-ahead.

- **Announce contract tested, one spelling** — tests `the_announce_topic_is_the_contracts` (manifest topic = W01 builder `topics::baremetal("NETWORK", [id, "announce"])`, and a published topic binds back to `NETWORK.json`) and `the_announce_row_is_described` (required row fields declared, table headers ⊆ payload fields, `module` values are folders of this tree). Read-only comparison with WEB.OsApi on 2026-10-30: `network_candidates.py` row keys = `payload.fields` (same set), `os_topics.CANDIDATE_TOPIC` = `{SYSTEM}/BareMetal/NETWORK/{node}/announce`. The publisher's own test against this file is handed off to WEB.OsApi. Verified: `cd PODS/POD.THICK/DISCOVERY.Engine/SRC && cargo test -p apkaudio-plugin-modules-network` (3 pass).
- **Announce payload described** — `NETWORK.json` gains `phase: live`, `implemented_by` (WEB.OsApi discovery_sweep.py) and `payload` {`retained`, `fields` with a line each}; the Candidates table's `node`/`last_seen` headers (which no row carried) became `id`/`announced_at`.
- **Shared reader** — `build.rs` and `src/lib.rs` call `apkaudio-ocabin` (DATA.ESP32 `SRC/ocabin`); the crate names only its `TREE`. Part of the DISCOVERY.Engine workspace (engine, node-baremetal and NMOS facade images), whose Dockerfiles already copy DATA.ESP32/SRC.
- **Unused deps** — `tokio` and the `apkaudio-contracts` path dependency dropped; contracts are a dev-dependency by SDK tag (the builder the test compares against). Crate 0.2.0. Tags: needs owner.
- **Router / switch / Wi-Fi topics have no publisher** — said in the data: those three manifests are `"phase": "planned"`.
- **CC-02** — the marker key is `phase`, not `status`; `check_state_words.py` 0 findings.
- **Standalone crate (unused deps / relative paths)** — no `workspace =`, `apkaudio-ocabin` by DATA.ESP32 rev (a06c158, applied by W02 from this batch's patch; engine members/ + [patch] 464b00d). Verified: `cd PODS/POD.THICK/DISCOVERY.Engine/SRC && cargo test --locked -p apkaudio-plugin-modules-network` (3 pass).
- **Standalone clone resolves from GitHub** — Verified 2026-10-30: `git archive HEAD` of DATA.NTP, DATA.PI and DATA.NETWORK, extracted alone, `cargo test` resolves `apkaudio-ocabin` (DATA.ESP32 35cc7e5) and the contracts (sdk-v0.6) from GitHub and passes (2 / 2 / 3).
- **Reader pinned by release tag** — `apkaudio-ocabin` now comes from DATA.ESP32 `tag = "esp32-v0.2.0"` (was `rev = "35cc7e5…"`). Verified: `git archive HEAD` with the new Cargo.toml, extracted alone, no lockfile: `cargo test` resolves `apkaudio-ocabin` at `esp32-v0.2.0#06e33527` from GitHub and passes; the monorepo build passes too.
- **Reader tag moved with the ESP32 releases** — `esp32-v0.3.0` (`76f9c5b`: its ocabin takes `sdk-v0.7`, so the tree no longer builds a second contracts copy at `sdk-v0.6`), then `esp32-v0.3.2` (`d24dab6`: ocabin accepts the ESP32 heartbeat family); the test's contracts dev-dependency is `sdk-v0.7`. Measured 2026-10-31: `git archive HEAD`, extracted alone, `cargo test` resolves `apkaudio-ocabin` at `esp32-v0.3.2#df4559e5` and passes (3). The committed `SRC/Cargo.lock` now records `esp32-v0.3.2#df4559e5` too (LOOSE-standalone-locks, regenerated in a `git archive HEAD` copy against GitHub): `cargo check --locked --all-targets` and `cargo test --locked` (3 pass) succeed standalone.
- **SDK `sdk-v0.9`** (PLAN-3432.01) — `SRC/Cargo.toml` takes the SDK at `tag = "sdk-v0.9"`; `apkaudio-ocabin` at `esp32-v0.4.0` (each released on `sdk-v0.9`); `SRC/Cargo.lock` re-resolved minimally against GitHub. Verified 2026-10-31: the tree alone (`git archive`, no `.cargo` patch) against GitHub, `cargo test --workspace --locked` in `SRC` — 3 pass; one `apkaudio-contracts` in the lock.

## Delivered 2026-11-11 – 2026-11-12

From this repository's own commits (the commit message is the record):

- pin sdk-v2.4 and the providers re-released on it (ROAD-3731: contracts 2.4.0 published) (`0a0382f`)

## Releases
- **Released `2.0.0`, tag `v2.0.0`** (2026-11-01, ROAD-3452, the owner's V2) — on `sdk-v2.0` (contracts 2.0.0); every manifest says 2.0.0; GitHub release `v2.0.0`.
