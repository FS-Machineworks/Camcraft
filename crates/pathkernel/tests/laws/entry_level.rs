//! #4300: the entry in its level. A lead crosses no cut made or planned,
//! no stay-down link and no lead of its level; the swath of the cuts made
//! at the depth of the level is a cleared column; a planner that does not
//! read the level is held to the law by a named refusal.

use super::common::curve;
use super::entry_stage::{band, edge_ring, p, pocket, pocket_ring, ring, stage};
use camcraft_geometry::geo2d::segments_cross;
use camcraft_pathkernel::entry::{Entry, EntryChoice, EntryKind, EntryPlanner, Exit, LEAD_CROSSES, Proof, lead_path};
use camcraft_pathkernel::guide::Family;
use camcraft_pathkernel::link::Level;
use camcraft_pathkernel::plan::Cut;
use camcraft_pathkernel::{KernelRegion, Point2, Refusal, Region, Verdict};

fn choice(k: EntryKind) -> EntryChoice {
    EntryChoice::new(k, 1.0, vec![]).unwrap()
}

fn open(xy: &[(f64, f64)]) -> Cut {
    Cut::new(curve(xy, false, 0, Family::Row), None).unwrap()
}

fn done(v: Verdict<Entry>) -> (Entry, Vec<String>) {
    match v {
        Verdict::Done { out, notes, .. } => (out, notes.iter().map(|n| n.text().to_owned()).collect()),
        other => panic!("the entry stage gives only done verdicts: {other:?}"),
    }
}

/// True when a segment of `a` crosses a segment of `b` properly.
fn cross(a: &[Point2], b: &[Point2]) -> bool {
    a.windows(2).any(|s| b.windows(2).any(|t| segments_cross(s[0], s[1], t[0], t[1])))
}

/// A short stroke across the middle of the lead of `e`, normal to it.
fn across(e: &Entry) -> Vec<Point2> {
    let lead = lead_path(e).unwrap();
    let mid = lead.len() / 2;
    let (a, b) = (lead[mid.saturating_sub(1)], lead[mid]);
    let (m, d) = (p(0.5 * (a.x + b.x), 0.5 * (a.y + b.y)), p(b.x - a.x, b.y - a.y));
    let len = d.x.hypot(d.y);
    let n = p(-d.y / len, d.x / len);
    vec![p(m.x - 2.0 * n.x, m.y - 2.0 * n.y), p(m.x + 2.0 * n.x, m.y + 2.0 * n.y)]
}

#[test]
fn an_arc_lead_never_crosses_a_cut_made_before_it() {
    let r = band(Region::empty());
    let to = edge_ring();
    let planned = [to.clone()];
    let free = done(stage().entry(&to, &r, &Region::empty(), &choice(EntryKind::ArcLead)).unwrap()).0;
    let stroke = across(&free);
    assert!(cross(&lead_path(&free).unwrap(), &stroke), "the stroke crosses the free lead");
    let made = [open(&[(stroke[0].x, stroke[0].y), (stroke[1].x, stroke[1].y)])];
    let level = Level::new(&made, &planned);
    let (e, notes) = done(stage().entry_in_level(&to, &r, &Region::empty(), &choice(EntryKind::ArcLead), level).unwrap());
    let lead = lead_path(&e).unwrap_or_default();
    assert!(!cross(&lead, &stroke), "the lead crosses the cut made before it: {lead:?}");
    assert!(notes.iter().any(|n| n.contains(LEAD_CROSSES)), "the refused try is named: {notes:?}");
}

#[test]
fn an_arc_lead_never_crosses_a_link_or_a_lead_before_it() {
    let r = band(Region::empty());
    let to = edge_ring();
    let planned = [to.clone()];
    let free = done(stage().entry(&to, &r, &Region::empty(), &choice(EntryKind::ArcLead)).unwrap()).0;
    let links = [across(&free)];
    let level = Level::new(&[], &planned).with_links(&links);
    let (e, _) = done(stage().entry_in_level(&to, &r, &Region::empty(), &choice(EntryKind::ArcLead), level).unwrap());
    assert!(!cross(&lead_path(&e).unwrap_or_default(), &links[0]), "the lead crosses the link before it");
}

#[test]
fn the_swath_of_the_cuts_made_in_the_level_is_a_cleared_column() {
    // A closed pocket with no air: with no cleared area an asked arc lead
    // has no entry. The ring at 10 mm is made; the next ring at 14 mm starts
    // inside its swath of radius 3.
    let r = pocket(40.0, 40.0, false);
    let next = ring(&[(14.0, 14.0), (26.0, 14.0), (26.0, 26.0), (14.0, 26.0)]);
    let (made, planned) = ([pocket_ring()], [next.clone()]);
    let asked = choice(EntryKind::ArcLead);
    assert!(stage().entry(&next, &r, &Region::empty(), &asked).is_err(), "no entry without the level");
    let level = Level::new(&made, &planned);
    let (e, _) = done(stage().entry_in_level(&next, &r, &Region::empty(), &asked, level).unwrap());
    assert_eq!(e.kind(), EntryKind::ClearedColumn);
    let Proof::InColumn(_) = e.proof() else { panic!("a column proof") };
    let ring_path: Vec<Point2> = [(10.0, 10.0), (30.0, 10.0), (30.0, 30.0), (10.0, 30.0), (10.0, 10.0)].iter().map(|&(x, y)| p(x, y)).collect();
    let at = e.descent().last().unwrap().at();
    let off = ring_path.windows(2).map(|w| camcraft_geometry::geo2d::point_segment_distance(at, w[0], w[1])).fold(f64::INFINITY, f64::min);
    assert!(off <= 0.01, "the disc comes down in the swath of the made ring: {at:?} is {off} off it");
    assert!(!cross(&lead_path(&e).unwrap_or_default(), &ring_path), "the lead crosses the made ring");
}

/// An entry planner that does not read the level: the stage's own entry.
struct Blind;

impl EntryPlanner for Blind {
    fn entry(&self, first: &Cut, r: &KernelRegion, cleared: &Region, e: &EntryChoice) -> Result<Verdict<Entry>, Refusal> {
        stage().entry(first, r, cleared, e)
    }
    fn exit(&self, last: &Cut, r: &KernelRegion, cleared: &Region) -> Result<Exit, Refusal> {
        stage().exit(last, r, cleared)
    }
}

#[test]
fn a_planner_that_does_not_read_the_level_is_refused_by_name_where_its_lead_crosses() {
    let r = band(Region::empty());
    let to = edge_ring();
    let planned = [to.clone()];
    let free = done(Blind.entry(&to, &r, &Region::empty(), &choice(EntryKind::ArcLead)).unwrap()).0;
    let links = [across(&free)];
    let crossing = Level::new(&[], &planned).with_links(&links);
    let refused = Blind.entry_in_level(&to, &r, &Region::empty(), &choice(EntryKind::ArcLead), crossing).unwrap_err();
    assert_eq!(refused.reason(), LEAD_CROSSES);
    let clear = Level::new(&[], &planned);
    assert!(Blind.entry_in_level(&to, &r, &Region::empty(), &choice(EntryKind::ArcLead), clear).is_ok());
}
