//! #8490: keeps the text and the SHA-256 digest of each mounted post
//! script per path, so a cache hit computes no digest again ("Frame cost"
//! in crates/ui/AGENTS.md: a still frame computes nothing, the frame
//! target is under 10 ms). The text decides the key: an edit that keeps
//! the file's modified time still moves the key. The per-path compute
//! count lets the counter test pin the still-frame rule.
//! Provenance: this repo's own Frame cost rule (#2238). No vendor material.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use super::first_traverse_entry::sha256;

/// One kept script: the last text read, its digest, and the count of the
/// times its digest was really computed for this path.
struct Kept {
    text: String,
    digest: [u8; 32],
    computes: u64,
}

static KEPT_SCRIPTS: OnceLock<Mutex<HashMap<String, Kept>>> = OnceLock::new();

fn kept_scripts() -> &'static Mutex<HashMap<String, Kept>> {
    KEPT_SCRIPTS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn lock() -> std::sync::MutexGuard<'static, HashMap<String, Kept>> {
    match kept_scripts().lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

/// The digest of `text` for the post at `path`: the kept digest while the
/// text is unchanged (a cache hit computes nothing), and a fresh SHA-256
/// when it changed. The compute count moves only with a fresh digest. One
/// entry per mounted post path; the map holds the small script texts for
/// the process lifetime.
pub(super) fn kept_digest(path: &str, text: &str) -> [u8; 32] {
    let mut kept = lock();
    if let Some(entry) = kept.get(path) {
        if entry.text == text {
            return entry.digest;
        }
    }
    let digest = sha256(text.as_bytes());
    let entry = kept
        .entry(path.to_owned())
        .or_insert(Kept { text: String::new(), digest: [0u8; 32], computes: 0 });
    entry.text = text.to_owned();
    entry.digest = digest;
    entry.computes += 1;
    digest
}

/// How many times the digest of the script at `path` was really computed
/// (#8490). A still frame computes nothing: the count does not move across
/// reads of an unchanged file. The counter test pins this ("Frame cost" in
/// crates/ui/AGENTS.md).
pub fn script_digest_computes(path: &str) -> u64 {
    lock().get(path).map_or(0, |entry| entry.computes)
}