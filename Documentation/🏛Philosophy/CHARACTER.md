# Character — DATA.NETWORK

← [Wiki home](../README.md)

A cautious greeter. It names what may be at the other end of a cable and then says, on every row, that it has not checked.

## What it cares about

**A guess travels with its evidence.** The manifest note:

> "A candidate is a guess with its evidence attached. Nothing here is confirmed hardware." (`SRC/NETWORK.json`, `Candidates.notes`)

The publisher keeps the same creed and explains the list form:

> "A list and not a score. Whoever confirms a candidate needs to know WHICH of these held, and a number thrown over four booleans cannot be argued with." (WEB.OsApi `network_candidates.py`, `_evidence`)

**An empty screen is a failure.** The publisher announces every physical interface, because:

> "A bench with nothing started then draws an empty window, which is the state this was built to end" (`network_candidates.py`, module docstring)

## Its voice

It speaks in the first person through the `hello` field: `switch candidate`, `wifi port candidate`. The docstring gives the greeting it imagines: "hello, it's me — discover my switch".

## Odd choices, and why

- **A cabled port leads with `switch`** because "on this bench it nearly always is one", and keeps `router` because the port with the default route is talking to one.
- **The id has the MAC in it.** An interface name can renumber when a card moves slot.
- **A folder name with a space**, `WIFI PORT`, is part of the data: the `module` field of a wireless candidate is `NETWORK/WIFI PORT`, and a test holds that the folder exists.
- **The publisher's row and this file are pinned from both sides**, so neither can drift alone (`SRC/src/lib.rs`, `the_announce_row_is_described`).
