//! #6571: the post library's entries, typed: one entry for each shipped post
//! whose file is in the post folder, for each other `.cps` file of that
//! folder and for each post of this session. An entry is made from the same
//! row that the MCP tool `list_posts` serialises (`post_store::builtin_row`,
//! `post_store::user_row`), so the page and the tool state one truth. A post
//! that does not load is an entry with a `problem` and no guessed facts.
//! Reading an entry runs its script's manifest: callers keep the list and
//! build it again only after a re-scan.
//! Provenance: our own view over `post_store`; no HSMWorks material involved.

use std::path::PathBuf;

use serde_json::Value;

use crate::post::dialect;
use crate::{post_store, posting};
use camcraft_post::data_scan::FolderScan;
use camcraft_post::session_files;

/// Where a post comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PostSource {
    /// A shipped post, by its registry name.
    Builtin,
    /// A `.cps` file of the post folder, or one the person loaded.
    File(PathBuf),
    /// A post that only this session holds (a browser pick or drop).
    Session,
}

/// One declared option of a post, as its manifest states it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PostOption {
    pub title: String,
    pub key: String,
    pub description: String,
}

/// One post of the library.
#[derive(Clone, Debug, PartialEq)]
pub struct PostEntry {
    /// What a document names: the registry name, or the file path as
    /// `PostRef::File` and the preferences keep it.
    pub id: String,
    /// What the list shows: the registry name, or the file label.
    pub name: String,
    pub source: PostSource,
    /// The machine kinds that the manifest states; `None`: it states none
    /// (a user script is then judged by its dialect at post time).
    pub serves: Option<Vec<String>>,
    pub extension: String,
    pub units: String,
    pub description: String,
    pub options: Vec<PostOption>,
    /// Why the script did not load, if it did not.
    pub problem: Option<String>,
}

impl PostEntry {
    /// Whether the entry states that it serves `kind`. `None`: it does not
    /// say, and nothing here guesses.
    #[must_use]
    pub fn serves_kind(&self, kind: crate::machine::Kind) -> Option<bool> {
        match (&self.source, &self.serves) {
            (PostSource::Builtin, _) => Some(posting::post_serves(&self.id, kind)),
            (_, Some(kinds)) => Some(kinds.iter().any(|k| k == kind.word())),
            (_, None) => None,
        }
    }

    /// The entry of a manifest row (`post_store::builtin_row` / `user_row`).
    #[must_use]
    pub fn from_row(row: &Value, id: String, name: String, source: PostSource) -> Self {
        let text = |k: &str| row.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
        let serves = row.get("serves").and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).map(str::to_owned).collect());
        let options = row
            .get("options")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .map(|o| {
                        let s = |k: &str| o.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
                        PostOption { title: s("title"), key: s("key"), description: s("description") }
                    })
                    .collect()
            })
            .unwrap_or_default();
        let problem = match row.get("problem") {
            Some(Value::String(s)) => Some(s.clone()),
            _ => row.get("serves").and_then(|s| s.get("problem")).and_then(Value::as_str).map(str::to_owned),
        };
        Self { id, name, source, serves, extension: text("extension"), units: text("program_units"), description: text("description"), options, problem }
    }
}

thread_local! {
    /// How many times this thread read the library (the frame-cost tests read it).
    static READS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// How many times this thread built the list: each build reads every script.
#[must_use]
pub fn reads() -> u64 {
    READS.with(std::cell::Cell::get)
}

/// The library for `scan` (the post folder as last read) and the posts of
/// this session: the shipped posts in table order, then the folder's other
/// files, then the session's.
#[must_use]
pub fn enumerate(scan: &FolderScan) -> Vec<PostEntry> {
    READS.with(|r| r.set(r.get().saturating_add(1)));
    let mut out: Vec<PostEntry> = posting::BUILTINS
        .iter()
        .filter(|(n, _)| scan.present.contains(n))
        .map(|(n, _)| PostEntry::from_row(&post_store::builtin_row(n), (*n).to_owned(), (*n).to_owned(), PostSource::Builtin))
        .collect();
    for (label, path) in &scan.extra {
        let id = path.display().to_string();
        out.push(PostEntry::from_row(&post_store::user_row(path), id, label.clone(), PostSource::File(path.clone())));
    }
    for name in session_files::post_names() {
        // A session post that a folder file of that name already stands for is one entry.
        if out.iter().any(|e| matches!(&e.source, PostSource::File(p) if p.as_path() == std::path::Path::new(&name))) {
            continue;
        }
        let row = session_files::post_text(&name).map_or_else(
            || serde_json::json!({ "problem": format!("{name}: this session no longer holds the script") }),
            |cps| {
                let mut row = post_store::manifest(&cps);
                if let (Some(o), Ok(Some(k))) = (row.as_object_mut(), dialect::declared_serves(&cps)) {
                    o.insert("serves".into(), serde_json::json!(k.iter().map(|k| k.word()).collect::<Vec<_>>()));
                }
                row
            },
        );
        out.push(PostEntry::from_row(&row, name.clone(), format!("{name} (this session)"), PostSource::Session));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_row_that_does_not_load_is_an_entry_with_its_reason_and_no_facts() {
        let e = PostEntry::from_row(&json!({ "problem": "no manifest", "file": "x.cps" }), "x".into(), "x".into(), PostSource::Session);
        assert_eq!(e.problem.as_deref(), Some("no manifest"));
        assert!((e.extension.as_str(), e.units.as_str(), e.description.as_str()) == ("", "", "") && e.options.is_empty() && e.serves.is_none());
        let bad = PostEntry::from_row(&json!({ "serves": { "problem": "dialect unreadable" } }), "y".into(), "y".into(), PostSource::Session);
        assert_eq!(bad.problem.as_deref(), Some("dialect unreadable"), "a refused dialect is a refusal too");
    }

    #[test]
    fn the_shipped_posts_are_entries_that_state_what_the_tool_states() {
        let scan = posting::post_scan();
        let list = enumerate(&scan);
        let shipped: Vec<_> = list.iter().filter(|e| e.source == PostSource::Builtin).collect();
        assert!(!shipped.is_empty() && shipped.len() == scan.present.len());
        for e in shipped {
            let row = post_store::builtin_row(&e.id);
            assert_eq!(e.problem.is_some(), row.get("problem").is_some(), "{}", e.name);
            assert_eq!(e.serves.as_ref().map(Vec::len), row["serves"].as_array().map(Vec::len), "{}", e.name);
            assert_eq!(e.serves_kind(crate::machine::Kind::Mill), Some(posting::post_serves(&e.id, crate::machine::Kind::Mill)));
        }
    }

    #[test]
    fn a_user_script_that_states_no_kind_serves_none_and_says_nothing() {
        let e = PostEntry::from_row(&json!({ "extension": ".nc" }), "a.cps".into(), "a.cps".into(), PostSource::File("a.cps".into()));
        assert_eq!(e.serves_kind(crate::machine::Kind::Mill), None);
        let mill = crate::machine::Kind::Mill;
        let s = PostEntry::from_row(&json!({ "serves": [mill.word()] }), "a.cps".into(), "a.cps".into(), PostSource::File("a.cps".into()));
        assert_eq!(s.serves_kind(mill), Some(true));
        assert_eq!(s.serves_kind(crate::machine::Kind::Lathe), Some(false));
    }
}
