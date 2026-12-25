# Principles — DATA.NETWORK

Ecosystem rules are cited, not copied: [Data handoff](../../../../../../Documentation/%F0%9F%8F%9BPhilosophy/DATA%20HANDOFF%20PHILOSOPHY.md), [Doctrine](../../../../../../Documentation/%F0%9F%8F%9BPhilosophy/Doctrine/goldenrule.md).

← [Wiki home](../README.md)

| Principle | Kept by | Where it breaks |
|---|---|---|
| **Data, not a container.** | no `Docker/`; JSON plus its reader crate | The reader `apkaudio-plugin-modules-network` is compiled into images as a `DISCOVERY.Engine/SRC` workspace member |
| **Unconfirmed until proven.** A description comes before confirmation; every announcement says `confirmed: false`. | `SRC/NETWORK.json` `description`, `payload.fields.confirmed` | — |
| **Say the evidence, not a score.** | `payload.fields.evidence`; `Candidates` columns | — |
| **One folder per thing**, each JSON named after its folder. | `SRC/ROUTER/ROUTER.json`, `SRC/SWITCH/SWITCH.json`, `SRC/WIFI PORT/WIFI PORT.json` | — |
| **The publisher and the description are one spelling.** | `SRC/src/lib.rs` tests `the_announce_topic_is_the_contracts`, `the_announce_row_is_described` | The test reads this file only; the publisher's side lives in WEB.OsApi |
| **Planned means planned.** | `phase: "planned"` on router, switch, Wi-Fi port | Their topics have no publisher |
