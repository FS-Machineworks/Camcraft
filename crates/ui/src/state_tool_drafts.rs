//! #4506: which drafts of the tool library editor hold edits that are not
//! applied: the holder, the body and the component stack (the form and the
//! typed name are `library_draft_changed`). Duplicate copies the applied
//! tool, so the footer disables it, and names each draft, while one holds.
//! Provenance: our own view state compared with the document; no HSMWorks
//! material involved.

use camcraft_app::holder_library;
use camcraft_app::model;
use camcraft_app::schema::{AssemblyLink, ToolBody};
use camcraft_app::tool_assembly as ta;
use camcraft_app::tool_body;

use super::tool_library_dialog::ToolEditorView;
use super::{CommandKind, State, ToolUi};

const EPS: f64 = 1e-9;

impl super::ToolProfileUi {
    /// #8275: the draft last mirrored the body `landed` (by identity).
    #[must_use]
    pub fn mirrors(&self, landed: Option<&std::sync::Arc<[camcraft_app::geometry::Triangle]>>) -> bool {
        match (landed, self.seen.as_ref()) {
            (None, None) => true,
            (Some(a), Some(b)) => std::sync::Arc::ptr_eq(a, b),
            _ => false,
        }
    }
}

impl State {

    /// The editor of the library window and the name of the tool in it, when
    /// the document has that tool. The editor's own holder and body drafts
    /// are read here, not `tool_profile_ui` and `tool_body_ui` (the shape
    /// window's).
    fn library_editor(&self) -> Option<(&super::tool_library_dialog::ToolEditorView, String)> {
        let e = self.tool_library.as_ref()?.editor.as_ref()?;
        let name = e.draft.name.clone();
        model::find_by_name(&self.world, &name).map(|_| (e, name))
    }

    /// The holder draft (a library pick, its gauge and projection, or the
    /// custom outline) differs from the holder the tool has.
    #[must_use]
    pub(crate) fn holder_draft_changed(&self) -> bool {
        self.holder_step().is_some()
    }

    /// #8275: the command that lands the holder draft when it differs from
    /// the holder the tool has: Apply profile's `SetToolProfile` when the
    /// outline (or the Parametric | Custom choice) differs, else Apply
    /// holder's `SetToolHolder` when the library pick, its gauge or its
    /// projection differs.
    #[must_use]
    fn holder_step(&self) -> Option<CommandKind> {
        let (e, name) = self.library_editor()?;
        let d = &e.holder;
        if d.tool != name {
            return None;
        }
        let landed = model::find_by_name(&self.world, &name).and_then(|x| tool_body::body_of(&self.world, &x));
        let spun = landed.as_ref().and_then(|b| b.spun.as_ref());
        if d.custom != spun.is_some() || (d.custom && spun.is_some_and(|s| s.points() != d.points.as_slice())) {
            return Some(CommandKind::SetToolProfile { name, points: d.custom.then(|| d.points.clone()) });
        }
        // A pick read before a body or stack landed is read again first
        // (`holder_pick_landed`), so it is not one.
        let pick = d.library.as_deref().filter(|_| d.mirrors(landed.as_ref().map(|b| &b.facets)))?;
        let step = CommandKind::SetToolHolder { name: name.clone(), entry: pick.to_owned(), gauge: Some(d.gauge), projection: Some(d.projection) };
        let Some(r) = landed.as_ref().and_then(|b| b.library.as_ref()) else {
            return Some(step);
        };
        let same_entry = self.holder_pick_landed(&name, pick, landed.as_ref());
        (!same_entry || (d.gauge - r.gauge_len).abs() > EPS || (d.projection - r.projection).abs() > EPS).then_some(step)
    }

    /// The library pick of the holder draft is not the holder the tool has.
    #[must_use]
    pub(crate) fn holder_pick_changed(&self) -> bool {
        matches!(self.holder_step(), Some(CommandKind::SetToolHolder { .. }))
    }

    /// The holder draft differs only because the tool got another length: its
    /// stick-out follows. A stick-out or a gauge length that the user typed
    /// after that is an edit, and so is another holder.
    #[must_use]
    pub(crate) fn holder_only_follows(&self) -> bool {
        let Some((e, name)) = self.library_editor() else { return false };
        let d = &e.holder;
        let landed = model::find_by_name(&self.world, &name).and_then(|x| tool_body::body_of(&self.world, &x));
        let same = d.library.as_deref().is_some_and(|pick| self.holder_pick_landed(&name, pick, landed.as_ref()));
        let gauge = landed.as_ref().and_then(|b| b.library.as_ref()).is_some_and(|r| (r.gauge_len - d.gauge).abs() <= EPS);
        d.reseeded && same && gauge && d.seeded.is_some_and(|s| (s - d.projection).abs() <= EPS)
    }

    /// #8275: the library holder `pick` (as the picker names it) is the
    /// one tool `name` sits in by reference in its body `landed`. A pick
    /// survives the re-mirror of the holder draft only then: after its own
    /// Apply. An imported body, a stack or an undo that lands another body
    /// takes it, so the footer cannot land it over that body later.
    #[must_use]
    pub(crate) fn holder_pick_landed(&self, name: &str, pick: &str, landed: Option<&camcraft_app::schema::ToolBody>) -> bool {
        let Some(r) = landed.and_then(|b| b.library.as_ref()) else {
            return false;
        };
        let tool = model::find_by_name(&self.world, name).and_then(|e| model::tool_of(&self.world, &e));
        let shank = tool.map_or(0.0, |t| t.shank_d);
        pick == r.entry || holder_library::resolve(pick, shank).is_ok_and(|e| e.name() == r.entry)
    }

    /// The body draft (an imported mesh, or a placement edit of the landed
    /// body) differs from the body the tool has. #8275: a draft that did
    /// not mirror the landed body (one Apply landed since, or an undo) is
    /// mirrored again before its next read, so it is not one: a lathe body
    /// lands placed in the turning frame, new facets the draft never saw.
    #[must_use]
    pub(crate) fn body_draft_changed(&self) -> bool {
        let Some((e, name)) = self.library_editor() else {
            return false;
        };
        let d = &e.body;
        let landed = model::find_by_name(&self.world, &name).and_then(|x| tool_body::body_of(&self.world, &x));
        if d.tool != name || !d.mirrors(landed.as_ref().map(|b| &b.facets)) {
            return false;
        }
        match landed.as_ref() {
            None => !d.facets.is_empty(),
            Some(b) => {
                !std::sync::Arc::ptr_eq(&b.facets, &d.facets)
                    || d.axis != [0.0, 0.0, 1.0]
                    || d.offset.abs() > EPS
                    || d.pieces != camcraft_app::tool_body_assembly::pieces_of(b)
            }
        }
    }

    /// The component stack draft differs from the stack the tool has. A
    /// draft read at an older `doc_version` is read again, so it is not one.
    #[must_use]
    pub(crate) fn stack_draft_changed(&self) -> bool {
        let Some((_, name)) = self.library_editor() else {
            return false;
        };
        let Some(d) = self.tool_library.as_ref().and_then(|v| v.stack.as_ref()) else {
            return false;
        };
        if d.tool != name || d.synced != self.doc_version {
            return false;
        }
        let stored = model::find_by_name(&self.world, &name)
            .and_then(|e| ta::assembly_of(&self.world, &e))
            .map(|a| a.0)
            .unwrap_or_default();
        d.links != stored
    }

    /// Each draft of the open editor with unapplied edits, in the order of
    /// the sections; the footer's one Apply lands them all (#8275). The footer reads the
    /// holder, body and stack drafts as of the previous frame (the page
    /// draw mirrors them after the footer); the lag is one frame at most.
    #[must_use]
    pub(crate) fn unapplied_drafts(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.library_draft_changed() {
            out.push("the tool form");
        }
        if self.holder_draft_changed() {
            out.push("the holder");
        }
        if self.body_draft_changed() {
            out.push("the body");
        }
        if self.stack_draft_changed() {
            out.push("the component stack");
        }
        out
    }
}

/// What the document held of the editor's tool when its drafts read it.
#[derive(Clone, Debug)]
pub struct StoredTool {
    tool: camcraft_app::tools::Tool,
    number: Option<u32>,
    body: Option<ToolBody>,
    stack: Option<Vec<AssemblyLink>>,
}

impl State {
    /// The document changed under the editor's drafts. A command that leaves
    /// this tool as it was (a new holder, another tool, their undo) keeps the
    /// typed form and the stack draft: only the version they stand at moves.
    /// A command that changes the tool reads them again, and when that drops
    /// an edit that was not applied, the status line says it.
    pub(super) fn follow_document(&mut self, e: &mut ToolEditorView) {
        let name = e.draft.name.clone();
        // A new tool follows no tool of the document, also when its name is taken.
        if e.fresh.is_some() || (e.stored.is_some() && e.synced == (name.clone(), self.doc_version)) {
            return;
        }
        let now = model::find_by_name(&self.world, &name).and_then(|x| {
            Some(StoredTool {
                tool: model::tool_of(&self.world, &x)?,
                number: model::tool_number_of(&self.world, &x),
                body: tool_body::body_of(&self.world, &x),
                stack: ta::assembly_of(&self.world, &x).map(|a| a.0),
            })
        });
        if let (Some(was), Some(now)) = (e.stored.as_ref(), now.as_ref())
            && e.synced.0 == name
        {
            let same = was.tool == now.tool && was.number == now.number;
            let form = !same && typed_over(&e.draft, was, now);
            if same {
                e.synced.1 = self.doc_version;
            }
            let mut lost = Vec::new();
            lost.extend(form.then_some("the tool form"));
            lost.extend((e.holder.tool == name && self.pick_goes(&name, &e.holder, was, now)).then_some("the holder"));
            if let Some(d) = self.tool_library.as_mut().and_then(|v| v.stack.as_mut()).filter(|d| d.tool == name && d.synced != self.doc_version) {
                if was.stack == now.stack {
                    d.synced = self.doc_version;
                } else if Some(&d.links) != was.stack.as_ref() && Some(&d.links) != now.stack.as_ref() && !d.links.is_empty() {
                    lost.push("the component stack");
                }
            }
            if !lost.is_empty() {
                let word = format!("{name} changed, which replaced its unapplied edits in {}", lost.join(", "));
                *self.status = if self.status.is_empty() { word } else { format!("{} - {word}", *self.status) };
            }
        }
        e.stored = now;
    }

    /// The holder pick or the drawn outline of `d` was not applied, and the
    /// body that is there now takes its place (`sync_tool_profile_ui`).
    fn pick_goes(&self, name: &str, d: &super::ToolProfileUi, was: &StoredTool, now: &StoredTool) -> bool {
        if d.mirrors(now.body.as_ref().map(|b| &b.facets)) {
            return false;
        }
        let outline = |s: &StoredTool| s.body.as_ref().and_then(|b| b.spun.as_ref()).is_some_and(|p| p.points() == d.points.as_slice());
        if d.custom {
            return !outline(was) && !outline(now);
        }
        let Some(pick) = d.library.as_deref() else { return false };
        let read = was.body.as_ref().and_then(|b| b.library.as_ref());
        let kept = read.is_some_and(|r| r.entry == pick && (r.gauge_len - d.gauge).abs() <= EPS && (r.projection - d.projection).abs() <= EPS);
        !kept && !self.holder_pick_landed(name, pick, now.body.as_ref())
    }
}

/// The form holds numbers that are neither the ones it read nor the ones the
/// tool has now, each as the form writes them.
fn typed_over(d: &ToolUi, was: &StoredTool, now: &StoredTool) -> bool {
    let as_form = |s: &StoredTool| (ToolUi::from_tool(&d.name, &s.tool, true).to_tool(), s.number.unwrap_or(0));
    let typed = (d.to_tool(), d.number);
    typed != as_form(was) && typed != as_form(now)
}
