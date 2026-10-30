# Delivery — DATA.NETWORK

← [Wiki home](../README.md)

No image or service of its own. `SRC/` is a `DISCOVERY.Engine/SRC` workspace member (`DISCOVERY.Engine/SRC/Cargo.toml` line 156), so it is copied into the Discovery Engine (`DISCOVERY.Engine/Docker/Dockerfile` line 64), `node-baremetal:local` (`NODE.BareMetal/Docker/Dockerfile` line 76) and broker (`DATABUS.Broker.MQTT/Docker/Dockerfile` line 64) images. The crate compiles the JSON in and reads it (`build.rs`, `src/lib.rs`); no service there consumes it.

Build check: `cd ../../DISCOVERY.Engine/SRC && cargo test -p apkaudio-plugin-modules-network` (reads and checks all 4 manifests). Smoke: `python3 .apk.scripts/smoke.py PODS/POD.THICK/DATA/DATA.NETWORK` (repo pushed) — [SMOKE.md](../%F0%9F%A7%A9Manual%20and%20Artifacts/SMOKE.md).

**Not automated:** no CI runs the reader, no live URL.
