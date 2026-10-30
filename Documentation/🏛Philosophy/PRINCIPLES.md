# Principles — DATA.NETWORK

Ecosystem rules are cited, not copied: [Data handoff](../../../../../../Documentation/%F0%9F%8F%9BPhilosophy/DATA%20HANDOFF%20PHILOSOPHY.md), [Doctrine](../../../../../../Documentation/%F0%9F%8F%9BPhilosophy/Doctrine/goldenrule.md).

← [Wiki home](../README.md)

| Principle | Kept by | Where it breaks |
|---|---|---|
| **Data, not a container.** | no `Docker/`; JSON plus its reader crate | The reader `apkaudio-plugin-modules-network` (`SRC/src/lib.rs`) is compiled into three images as a `DISCOVERY.Engine/SRC` workspace member |
| **Unconfirmed until proven.** The root frame describes what sits on an interface *before* anything has confirmed it; identity comes from discovery. | `SRC/NETWORK.json` `description` | — |
| **One folder per thing**, each JSON named after its folder, same `OcaBin`/`OcaBlock` shape as `DATA.ESP32`. | `SRC/ROUTER/ROUTER.json`, `SRC/SWITCH/SWITCH.json`, `SRC/WIFI PORT/WIFI PORT.json` | — |
| **Described is not implemented.** | `SRC/src/lib.rs` | Only the reader crate reads them (`cargo test`); no running service consumes them yet |
