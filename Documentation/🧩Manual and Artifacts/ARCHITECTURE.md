# Architecture — DATA.NETWORK

← [Wiki home](../README.md)

Four AES70-shaped frames describing what may be on the far end of an interface, plus the crate that reads them.

```
SRC/NETWORK.json                 the module (one OcaBin)
SRC/ROUTER/ROUTER.json           a router
SRC/SWITCH/SWITCH.json           a switch
SRC/WIFI PORT/WIFI PORT.json     a Wi-Fi port
SRC/Cargo.toml, build.rs, src/   apkaudio-plugin-modules-network, the manifests' reader
```

Each file is `{ "<Name>": { "type": "OcaBin", "blocks": { "<Block>": { "type": "OcaBlock", "fields": {…} } } } }`, fields carrying widget type and AES70 class as in `DATA.ESP32`. Read them directly; check with `python3 -m json.tool` on each file.
