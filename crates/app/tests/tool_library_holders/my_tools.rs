//! #7637: what goes into My tools comes back the same. A component id is
//! unique in one document only, so two jobs can hold `arbor-1` with two gauge
//! lengths. Pinned: both tools keep their own arbor, body, cutter and stack,
//! whichever row stands first; a tool that the strict reader refuses does not
//! stop the save of a different one. Provenance: our own tests over our own
//! store and commands.

use std::path::PathBuf;

use camcraft_app::commands::{AddTool, EditDocumentComponent, History, ImportTools, SetToolAssembly, SetToolBody, SetToolCutter, UpsertDocumentComponent};
use camcraft_app::model;
use camcraft_app::my_tools as store;
use camcraft_app::schema::DocumentComponent;
use camcraft_app::tool_assembly::{self as ta, components};
use camcraft_app::tool_library::{LibraryTool, export_tool_library, parse_tool_library};
use camcraft_app::tools::{Tool, ToolKind};
use camcraft_app::world::new_world;
use camcraft_tools::component::{ComponentKind, ToolComponent};
use camcraft_tools::component_geometry::{ComponentBody, ComponentGeometry};
use camcraft_tools::spun::SpunPoint;
use flecs_ecs::prelude::World;

use super::super::assembly_cmds::{INSERT, code, fly, insert, link, on};
use super::super::{DRAWN, MESH, cat, source};

const ARBOR: &str = "arbor-1";

/// A library file of its own for one test; the folder goes with the value.
struct Shelf(PathBuf);

impl Shelf {
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("camcraft_my_tools_whole_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Self(dir)
    }

    fn path(&self) -> PathBuf {
        store::library_path(&self.0)
    }

    fn tools(&self) -> Vec<LibraryTool> {
        store::load(&self.path()).expect("My tools reads")
    }

    fn tool(&self, name: &str) -> LibraryTool {
        self.tools().into_iter().find(|t| t.name == name).unwrap_or_else(|| panic!("My tools holds '{name}'"))
    }
}

impl Drop for Shelf {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The arbor `id` with the gauge length `len`.
fn arbor(id: &str, len: f64) -> (ToolComponent, ComponentGeometry) {
    let p = SpunPoint::line;
    let body = ComponentBody::new(vec![p(0.0, 0.0), p(0.0, 25.0), p(len, 25.0), p(len, 0.0)], -len).expect("body");
    let kind = ComponentKind::AdaptiveItem { mcs: code("BT40"), csw: code("CYL 20") };
    (ToolComponent::new(id, "Arbor", kind).expect("arbor"), ComponentGeometry::axial("CSW", len, Some(body)).expect("geometry"))
}

/// A job with one tool on the arbor `arbor-1` of the gauge length `len`, which
/// is the first or the last row of the component table.
fn job(tool: &str, len: f64, arbor_first: bool) -> (World, History) {
    let (w, mut h) = (new_world(), History::default());
    let mut rows = vec![arbor(ARBOR, len), fly("fly-25", 12.5), insert("CCMT09T304")];
    if !arbor_first {
        rows.rotate_left(1);
    }
    for (c, g) in rows {
        h.execute(&w, UpsertDocumentComponent::new(&w, c, g).expect("row"));
    }
    let blank = Tool { kind: ToolKind::BullNose, diameter: 20.0, corner_r: 0.2, flute_len: 5.0, shank_d: 20.0, ..cat("EM-1200-2FL") };
    h.execute(&w, AddTool::new(&w, tool, blank).expect("tool"));
    let stack = vec![link(ARBOR, None), link("fly-25", on(0, None)), link(INSERT, on(1, Some("CSW1")))];
    h.execute(&w, SetToolAssembly::new(&w, tool, stack).expect("stack"));
    (w, h)
}

/// The tool as its document states it.
fn stated(w: &World, name: &str) -> LibraryTool {
    let all = parse_tool_library(&export_tool_library(w).expect("export")).expect("reads");
    all.into_iter().find(|t| t.name == name).expect("the tool")
}

/// The rows that the stack of `t` names, in the order of the stack.
fn rows(t: &LibraryTool) -> Vec<DocumentComponent> {
    let a = t.assembly.as_ref().expect("a stack");
    a.stack.0.iter().map(|l| a.rows.iter().find(|(_, r)| r.component.id() == l.component).expect("the row").1.clone()).collect()
}

/// The gauge length of the arbor that the stack names, and the one that the
/// tool gets when its stack is resolved again (the next edit does that).
fn gauges(t: &LibraryTool) -> (f64, f64) {
    let r = rows(t);
    let a = t.assembly.as_ref().expect("a stack");
    let again = ta::derive(&t.name, &t.tool, &a.stack.0, &r).expect("resolves");
    (-r[0].geometry.port("CSW").expect("the port").origin()[2], again.gauge_len)
}

/// Everything of a tool but its number and the ids of its rows.
fn assert_whole(was: &LibraryTool, now: &LibraryTool) {
    let n = &was.name;
    assert_eq!(was.tool, now.tool, "{n}: the record");
    assert_eq!(was.body, now.body, "{n}: the holder body");
    assert_eq!(was.cutter, now.cutter, "{n}: the drawn cutter");
    assert_eq!(was.assembly.is_some(), now.assembly.is_some(), "{n}: the stack");
    if was.assembly.is_none() {
        return;
    }
    let mounts = |t: &LibraryTool| t.assembly.iter().flat_map(|a| a.stack.0.iter().map(|l| l.mount.clone())).collect::<Vec<_>>();
    assert_eq!(mounts(was), mounts(now), "{n}: how the parts sit");
    let content = |t: &LibraryTool| {
        let part = |r: DocumentComponent| (r.component.name().to_owned(), r.component.kind().clone(), r.geometry, r.milling, r.running, r.lathe_body, r.mesh);
        rows(t).into_iter().map(part).collect::<Vec<_>>()
    };
    assert_eq!(content(was), content(now), "{n}: the content of its rows");
}

/// Two jobs with the id `arbor-1` for two arbors: both tools stay whole, in
/// each order of the save and of the rows.
#[test]
fn two_jobs_with_one_component_id_keep_their_own_arbor() {
    let mut seen = Vec::new();
    for (first, second) in [(true, false), (false, true), (true, true)] {
        let shelf = Shelf::new(&format!("two_{first}_{second}"));
        let (one, _h1) = job("Long", 90.0, first);
        let (two, _h2) = job("Short", 50.0, second);
        for (w, name) in [(&one, "Long"), (&two, "Short")] {
            store::add_from(w, name, &shelf.path()).expect("saved");
        }
        let (long, short) = (shelf.tool("Long"), shelf.tool("Short"));
        let was = (gauges(&stated(&one, "Long")), gauges(&stated(&two, "Short")));
        seen.push(((first, second), was, (gauges(&long), gauges(&short)), (long, short), (stated(&one, "Long"), stated(&two, "Short"))));
    }
    let short: Vec<_> = seen.iter().map(|(order, was, now, ..)| (order, was, now)).collect();
    assert!(seen.iter().all(|(_, was, now, ..)| was == now), "(order, (Long, Short) before, (Long, Short) after), each (row, resolved again): {short:#?}");
    for (_, _, _, now, was) in &seen {
        assert_whole(&was.0, &now.0);
        assert_whole(&was.1, &now.1);
    }
}

/// #7153: a thread mill of a machine's tool table has no pitch, and the strict
/// reader refuses it. That is no reason to refuse the end mill beside it.
#[test]
fn a_tool_that_the_reader_refuses_does_not_stop_the_save_of_a_different_tool() {
    let shelf = Shelf::new("pitch");
    let (w, mut h) = (new_world(), History::default());
    h.execute(&w, AddTool::new(&w, "Mill", cat("EM-0600-4FL")).expect("tool"));
    let thread = camcraft_app::tools::catalog().into_iter().find(|(_, t)| t.kind == ToolKind::ThreadMill).expect("a thread mill").1;
    let bare = LibraryTool::bare("Thread", Tool { pitch: 0.0, ..thread });
    h.execute(&w, ImportTools::new(&w, vec![bare]).expect("a table lands it"));
    let whole = parse_tool_library(&export_tool_library(&w).expect("export"));
    assert!(whole.is_err_and(|why| why.contains("Thread")), "the reader refuses the thread mill");
    assert_eq!(store::add_from(&w, "Mill", &shelf.path()).as_deref(), Ok("Mill"));
    let before = std::fs::read(shelf.path()).expect("the file");
    assert!(store::add_from(&w, "Thread", &shelf.path()).is_err_and(|why| why.contains("'Thread'")), "the tool itself is refused by name");
    assert_eq!(std::fs::read(shelf.path()).expect("the file"), before, "and nothing is written");
}
