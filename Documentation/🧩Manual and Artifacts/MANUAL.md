# DATA.NETWORK — manual

← [Wiki home](../README.md)

## Purpose

This repository describes what can be on the far end of a network interface. It holds four manifest files and a reader. It is data. No container runs from it.

| Manifest | Phase | Describes |
|---|---|---|
| `SRC/NETWORK.json` | live | one candidate announcement for each physical interface |
| `SRC/ROUTER/ROUTER.json` | planned | the box that owns the default route |
| `SRC/SWITCH/SWITCH.json` | planned | a managed switch at the end of a cable |
| `SRC/WIFI PORT/WIFI PORT.json` | planned | the access point of a radio |

The picture shows the output of a `jq` command on the four files.

![Path, key, phase and topic of each network manifest](../📸Shots/network-manifests.png)

## Before you start

- You need the APK.audio monorepo to build the crate with the local reader.
- You need `jq` to view the files as shown.

## Check the manifests

1. Go to `PODS/POD.THICK/DISCOVERY.Engine/SRC`.
2. Run the tests:

```bash
cargo test -p apkaudio-plugin-modules-network
```

3. Print the catalogue:

```bash
cargo run -q -p apkaudio-plugin-modules-network
```

## Read a candidate

OsApi publishes one retained message for each physical interface of the host. It also gives the same rows at `GET /api/network/candidates`.

1. Subscribe to `APK.audio/System/BareMetal/NETWORK/+/announce`.
2. Read `interface` and `candidate_for`.
3. Read `evidence`. It lists the facts that support the guess.
4. Read `confirmed`. It is always false.

CAUTION: A candidate is a guess. Do not treat it as hardware.

The sweep reads the kernel interface data only. It sends no packet to the switch or router.

## Troubleshooting

| Problem | Cause | Action |
|---|---|---|
| The candidate list is empty | The host has no physical interface, or OsApi cannot load `interfaces_report.py` | Check that the BareMetal source is in the image |
| `cargo test` reports `table header ... is not a payload field` | A column in `Candidates` is not in `payload.fields` | Add the field or remove the column |
| `cargo test` reports `phase live but no implemented_by` | A live manifest names no publisher | Name the publisher |
| An interface has no `carrier` evidence | No cable, or the radio is not associated | Check the cable or the radio |

## Limits

- The router, switch and Wi-Fi manifests have no publisher.
- The repository does not configure any network device.
- A switch and a router are both candidates for one cabled port. Nothing in this repository decides between them.
