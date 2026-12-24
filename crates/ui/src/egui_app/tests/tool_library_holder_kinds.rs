//! Page 9 (flow v2 slice 34b): the Holders page shows each holder of the
//! library and each connection kind of a document holder, and the search
//! finds each of them by its name, its taper, its clamp and its shank size.
//! The expected rows come from `holder_library::library()` and from
//! `ConnectionCode`, not from the page's own row builder.
//! Gate map: covers ui::egui_app::tool_library_dialog, ui::state.
//! Provenance: our own structural tests; no HSMWorks material involved.

use camcraft_app::commands::UpsertDocumentComponent;
use camcraft_app::component::{ComponentKind, ToolComponent};
use camcraft_app::component_geometry::{ComponentBody, ComponentGeometry};
use camcraft_app::connection_code::ConnectionCode;
use camcraft_app::holder_library::{self, Clamp};
use camcraft_app::spun::SpunPoint;

use super::tool_library_editor::H;
use super::tool_library_holders_ui::open_holders;
use super::*;
use crate::egui_app::tool_library_dialog::holders;

fn set_query(h: &mut H, text: &str) {
    if let Some(v) = h.state_mut().state.tool_library.as_mut() {
        v.holders.filter = text.to_owned();
    }
    h.run_steps(3);
}

/// The names of the rows that the page lists now, in the library's groups.
fn listed(h: &H) -> Vec<String> {
    let view = h.state().state.tool_list.holders.view();
    view.groups.iter().flat_map(|g| g.rows.iter().map(|r| r.name.clone())).collect()
}

fn code(text: &str) -> ConnectionCode {
    ConnectionCode::parse(text).unwrap_or_else(|e| panic!("connection code {text}: {e}"))
}

#[test]
fn each_library_holder_is_listed_and_found_by_name_taper_clamp_and_bore() {
    let mut h = shell_harness();
    h.run_steps(2);
    open_holders(&mut h);
    let lib = holder_library::library();
    assert!(lib.len() >= 40, "the library of main: {} holders", lib.len());
    let mut all = listed(&h);
    all.sort();
    let mut want: Vec<String> = lib.iter().map(|e| e.name()).collect();
    want.sort();
    assert_eq!(all, want, "with no search the page lists each holder of the library once");
    for e in &lib {
        let name = e.name();
        // A clamp kind and a bore of the entry, from the entry itself.
        let bore = match e.clamp {
            Clamp::Er(er) => er.max_bore,
            Clamp::Weldon { bore, .. } | Clamp::Shrink { bore, .. } | Clamp::Hydraulic { bore, .. } => bore,
        };
        let taper = e.taper.map_or("straight shank", |t| t.name);
        let words = match e.clamp {
            Clamp::Er(_) => "collet",
            Clamp::Weldon { .. } => "weldon",
            Clamp::Shrink { .. } => "shrink",
            Clamp::Hydraulic { .. } => "hydraulic",
        };
        for query in [name.clone(), format!("{taper} {words}"), format!("{} {}", name.to_lowercase(), bore)] {
            set_query(&mut h, &query);
            assert!(listed(&h).contains(&name), "the search {query:?} finds {name}");
        }
    }
    // A search that nothing matches lists nothing, and no holder matches a clamp it lacks.
    set_query(&mut h, "no such holder zz");
    assert!(listed(&h).is_empty());
    set_query(&mut h, "hydraulic");
    let hyd = listed(&h);
    assert!(!hyd.is_empty() && hyd.iter().all(|n| lib.iter().any(|e| e.name() == *n && matches!(e.clamp, Clamp::Hydraulic { .. }))), "{hyd:?}");
}

/// One adapter or holder of the document for a connection on each side.
fn document_row(id: &str, mcs: &str, csw: &str) -> (ToolComponent, ComponentGeometry) {
    let p = SpunPoint::line;
    let body = ComponentBody::new(vec![p(0.0, 0.0), p(0.0, 25.0), p(50.0, 25.0), p(50.0, 0.0)], -50.0).expect("body");
    let kind = ComponentKind::AdaptiveItem { mcs: code(mcs), csw: code(csw) };
    let c = ToolComponent::new(id, &format!("Doc {id}"), kind).unwrap_or_else(|e| panic!("{id}: {e:?}"));
    (c, ComponentGeometry::axial("CSW", 50.0, Some(body)).expect("geometry"))
}

/// Each connection kind of `ConnectionCode`, as a text of the code.
const KINDS: [&str; 14] = [
    "BT40", "CAT40", "HSK-A63", "PSC 63", "KM 63", "ER32", "WELDON 20", "CYL 20", "TTS", "VDI 30", "BMT 55", "RECT 20x20", "ARBOR 22",
    "CUSTOM:Zeta",
];

#[test]
fn a_document_holder_of_each_connection_kind_is_listed_and_found() {
    let mut h = shell_harness();
    h.run_steps(2);
    let mut want: Vec<(String, String)> = Vec::new();
    for (n, kind) in KINDS.iter().enumerate() {
        // As the tool side of a BT40 holder, and as the machine side of an adapter on a plain shank.
        for (id, mcs, csw) in [(format!("tool-{n:02}x"), "BT40", *kind), (format!("mach-{n:02}x"), *kind, "CYL 20")] {
            let (c, g) = document_row(&id, mcs, csw);
            let st = &mut h.state_mut().state;
            let cmd = UpsertDocumentComponent::new(&st.world, c, g).expect("upsert");
            st.history.execute(&st.world, cmd);
            want.push((format!("Doc {id}"), if id.starts_with("tool-") { csw.to_owned() } else { mcs.to_owned() }));
        }
    }
    h.state_mut().state.doc_version += 1;
    h.run_steps(2);
    open_holders(&mut h);
    let shown = listed(&h);
    for (name, side) in &want {
        assert!(shown.contains(name), "{name} ({side}) is listed");
    }
    for (name, side) in &want {
        // The text of the code as the page writes it, in lower case.
        let text = code(side).to_string();
        set_query(&mut h, &text);
        assert!(listed(&h).contains(name), "the search {text:?} finds {name}");
        set_query(&mut h, name);
        assert_eq!(listed(&h), vec![name.clone()], "the name finds the one row");
    }
    // The library rows of the same page are still there beside them.
    set_query(&mut h, "");
    assert_eq!(listed(&h).len(), want.len() + holders::rows().len());
}
