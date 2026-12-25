# Design ideas and directions — DATA.NETWORK

← [Wiki home](../README.md)

Ideas that the code, its comments and its history show. Roadmap items live only in the root `Documentation/🛣Roadmap/roadmap.htm`.

- **Narrow the guess in stages.** The candidate is the first stage: an interface plus the set of things it can be. The publisher states that narrowing is confirmation and is not its job. The three planned manifests describe what a confirmed far end would report.
- **A candidate is a module before it is a device.** This lets the Bare Metal display list it at once (`network_candidates.MODULE_FOR` comment).
- **Evidence over probing.** The live part reads `/sys` only, so it can run on every sweep on a bench with no route off the site.
- **One reader for all DATA trees.** The crate names its tree and calls `apkaudio-ocabin`; the history moved the dependency from `rev` to release tags (`51da782`, ROAD-3452, ROAD-3535, ROAD-3731).
