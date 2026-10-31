//! The reader for this repository's OcaBin manifests (Bare Metal rule 1:
//! write the reader first). Every `*.json` under `SRC/` is compiled in by
//! `build.rs`; the rules every manifest keeps are the shared
//! `apkaudio-ocabin` crate's (DATA.ESP32 `SRC/ocabin`), and this crate names
//! only its tree — plus the one live contract it carries: the `announce` row
//! WEB.OsApi `discovery_sweep.py` publishes.

include!(concat!(env!("OUT_DIR"), "/manifests.rs"));

pub use apkaudio_ocabin::{Module, Phase, Tree, SCHEMA_VERSION};
use serde_json::Value;

/// The contract's BareMetal target this tree publishes under.
pub const TARGET: &str = "NETWORK";
/// The placeholder a manifest writes where the node's name goes.
pub const NODE_PLACEHOLDER: &str = "{node}";
/// The root manifest — the live one (`announce`).
pub const ANNOUNCE_MANIFEST: &str = "NETWORK.json";

/// The NETWORK tree, compiled in.
pub const TREE: Tree = Tree { target: TARGET, placeholder: NODE_PLACEHOLDER, manifests: MANIFESTS, folders: FOLDERS, strays: STRAYS };

/// `APK.audio/System/BareMetal/NETWORK/{node}`, built from the contract.
pub fn topic_root() -> String {
    TREE.topic_root().expect("NETWORK is a declared bareMetal target")
}

/// Read every compiled-in manifest; fails on the first broken one.
pub fn read() -> Result<Vec<Module>, String> {
    TREE.read()
}

/// The announce row's field names, as `NETWORK.json` `payload.fields`
/// declares them (the publisher's side is pinned by WEB.OsApi's test against
/// this same file).
pub fn announce_fields() -> Vec<String> {
    let text = MANIFESTS.iter().find(|(p, _)| *p == ANNOUNCE_MANIFEST).expect("NETWORK.json").1;
    let doc: Value = serde_json::from_str(text).expect("NETWORK.json reads");
    doc["NETWORK"]["payload"]["fields"].as_object().expect("payload.fields").keys().cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use apkaudio_contracts::topics::baremetal;

    #[test]
    fn every_manifest_reads() {
        let all = read().unwrap();
        assert!(!all.is_empty());
        assert_eq!(topic_root(), "APK.audio/System/BareMetal/NETWORK/{node}");
    }

    /// The announce topic is the contract's builder output, so the manifest,
    /// the contract and WEB.OsApi (`os_topics.CANDIDATE_TOPIC`, tested against
    /// this file on its side) spell it one way.
    #[test]
    fn the_announce_topic_is_the_contracts() {
        let all = read().unwrap();
        let announce = all.iter().find(|m| m.path == ANNOUNCE_MANIFEST).unwrap();
        assert_eq!(announce.phase, Phase::Live);
        assert_eq!(announce.topic.replace(NODE_PLACEHOLDER, "enp12s0-345A60BE6FE8"), baremetal(TARGET, &["enp12s0-345A60BE6FE8", "announce"]).unwrap());
        // a published row binds back to this manifest
        assert_eq!(TREE.bind(&all, "APK.audio/System/BareMetal/NETWORK/enp12s0-345A60BE6FE8/announce").unwrap().path, ANNOUNCE_MANIFEST);
    }

    /// What the publisher puts in a row, and what the table shows of it.
    #[test]
    fn the_announce_row_is_described() {
        let fields = announce_fields();
        for must in ["id", "interface", "kind", "module", "candidate_for", "evidence", "confirmed", "announced_at"] {
            assert!(fields.iter().any(|f| f == must), "payload.fields lacks {must}");
        }
        let text = MANIFESTS.iter().find(|(p, _)| *p == ANNOUNCE_MANIFEST).unwrap().1;
        let doc: Value = serde_json::from_str(text).unwrap();
        for h in doc["NETWORK"]["blocks"]["Candidates"]["headers"].as_array().unwrap() {
            assert!(fields.iter().any(|f| f == h.as_str().unwrap()), "table header {h} is not a payload field");
        }
        // `module` names a manifest folder of this tree
        for module in ["SWITCH", "WIFI PORT"] {
            assert!(FOLDERS.contains(&module), "{module} is not a folder of this tree");
        }
    }
}
