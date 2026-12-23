//! #8368 pins: a 2D Contour pass link Keep down feeds ring to ring only where
//! the level above cut that way, or where the drop is at most one stepdown.
//! The pin measures the axial engagement of every feed of the issue's input
//! on a height grid of the stock (a flat end mill's disc lowers the grid).
//! Provenance: our own height-grid reading of the path; no vendor material
//! consulted.

use crate::cl::{MoveKind, Toolpath};
use crate::geo2d::{Loop, Point2, Region};
use crate::links::{Link, Links};
use crate::machining2d::{ContourParams, Lead, Side, contour};
use crate::machining3d::Entry3D;

/// Grid pitch (mm) and the reading's margin inside the tool radius.
const PITCH: f64 = 0.15;
const INSET: f64 = 0.05;

/// A height grid over `[lo, hi]^2`, every cell at `top`.
struct Grid {
    lo: f64,
    n: usize,
    h: Vec<f64>,
}

impl Grid {
    fn new(lo: f64, hi: f64, top: f64) -> Self {
        let n = ((hi - lo) / PITCH).ceil() as usize + 1;
        Self { lo, n, h: vec![top; n * n] }
    }

    /// The cells under a disc of radius `r` at `c`.
    fn disc(&self, c: Point2, r: f64) -> Vec<usize> {
        let idx = |v: f64| ((v - self.lo) / PITCH).round().clamp(0.0, (self.n - 1) as f64) as usize;
        let (i0, i1, j0, j1) = (idx(c.x - r), idx(c.x + r), idx(c.y - r), idx(c.y + r));
        let mut out = Vec::new();
        for j in j0..=j1 {
            for i in i0..=i1 {
                let (x, y) = (self.lo + i as f64 * PITCH, self.lo + j as f64 * PITCH);
                if (x - c.x).hypot(y - c.y) <= r {
                    out.push(j * self.n + i);
                }
            }
        }
        out
    }

    /// The axial engagement of a tool tip at `z` over `c`, then cut there.
    fn cut(&mut self, c: Point2, z: f64, r: f64) -> f64 {
        let cells = self.disc(c, r);
        let deep = cells.iter().map(|&k| self.h[k] - z).fold(0.0_f64, f64::max);
        for k in cells {
            self.h[k] = self.h[k].min(z);
        }
        deep
    }
}

/// The deepest axial engagement of any feed of `tp` (move index, depth).
/// A plunge cuts the grid but is not read: a substituted dive is warned
/// on the path by its own law (#5730), the link law is about the feeds.
fn deepest_feed(tp: &Toolpath, top: f64, tool_r: f64) -> (usize, f64) {
    let mut g = Grid::new(-10.0, 70.0, top);
    let r = tool_r - INSET;
    let mut worst = (usize::MAX, 0.0_f64);
    for (i, m) in tp.moves.iter().enumerate() {
        if m.kind == MoveKind::Rapid {
            continue;
        }
        for (a, b) in m.segments3(0.01) {
            let len = (b.x - a.x).hypot(b.y - a.y);
            let steps = (len / PITCH).ceil().max(1.0) as usize;
            for s in 0..=steps {
                let t = s as f64 / steps as f64;
                let c = Point2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
                let d = g.cut(c, a.z + (b.z - a.z) * t, r);
                if m.kind == MoveKind::Feed && d > worst.1 {
                    worst = (i, d);
                }
            }
        }
    }
    worst
}

fn square(x0: f64, s: f64) -> Loop {
    let p = |x: f64, y: f64| Point2::new(x0 + x, x0 + y);
    Loop::new(vec![p(0.0, 0.0), p(s, 0.0), p(s, s), p(0.0, s)]).expect("square")
}

/// The issue's input: a 60 mm square with a 30 mm hole, Side Inside,
/// conventional, D6, a 5 mm linear lead, entry Plunge, level link
/// Clearance, pass link Keep down, transition `transition`.
fn params(transition: Option<Entry3D>, stepdown: f64, bottom_z: f64) -> ContourParams {
    let mut links = Links { level: Link::Clearance, pass: Link::KeepDown, transition, ..Links::PLANAR };
    links.approach.center_cutting = true;
    ContourParams {
        tool_diameter: 6.0,
        stock_to_leave: 0.0,
        clearance_z: 46.5,
        retract_z: 41.5,
        top_z: 36.5,
        bottom_z,
        stepdown,
        feed: 1000.0,
        plunge_feed: 300.0,
        climb: false,
        side: Side::Inside,
        lead: Lead::Linear { length: 5.0 },
        tolerance: 0.01,
        tab_count: 0,
        tab_width: 0.0,
        tab_height: 0.0,
        entry: Entry3D::Plunge,
        helix_radius: 1.0,
        blend_turns: false,
        blend_radius: None,
        links,
        picks: Default::default(),
        stock_footprint: None,
        stock_solid: None,
    }
}

fn region() -> Region {
    Region::new(vec![square(0.0, 60.0), square(15.0, 30.0)]).expect("region")
}

fn worst(transition: Option<Entry3D>, stepdown: f64, bottom_z: f64) -> (usize, f64) {
    let tp = contour(&region(), &params(transition, stepdown, bottom_z)).expect("contour");
    deepest_feed(&tp, 36.5, 3.0)
}

#[test]
fn keep_down_ring_link_under_an_arc_transition_never_feeds_deeper_than_one_stepdown() {
    // On main the ring-to-ring feed of the second level ran 8 mm deep: the
    // first level lifted on that way, the second stayed down on it.
    let (at, d) = worst(Some(Entry3D::Arc), 4.0, 21.5);
    assert!(d <= 4.0 + 0.05, "feed {at} cuts {d:.3} mm deep, more than the 4 mm stepdown");
}

#[test]
fn keep_down_ring_link_with_a_five_mm_stepdown_never_feeds_deeper_than_one_stepdown() {
    // The issue's second reading: 10 mm deep with stepdown 5 and Bottom Z 16.
    let (at, d) = worst(Some(Entry3D::Arc), 5.0, 16.0);
    assert!(d <= 5.0 + 0.05, "feed {at} cuts {d:.3} mm deep, more than the 5 mm stepdown");
}

#[test]
fn keep_down_ring_link_without_a_transition_stays_within_one_stepdown() {
    // The control of the issue's table: no transition read 4.0 mm already.
    let (at, d) = worst(None, 4.0, 21.5);
    assert!(d <= 4.0 + 0.05, "feed {at} cuts {d:.3} mm deep, more than the 4 mm stepdown");
}


#[test]
fn the_lift_names_the_uncut_stock_and_a_cut_way_still_stays_down() {
    use super::UNCUT_ABOVE;
    let said = |t: Option<Entry3D>| {
        let tp = contour(&region(), &params(t, 4.0, 21.5)).expect("contour");
        tp.notes.iter().any(|n| n.contains(UNCUT_ABOVE))
    };
    // Arc: the first level lifted on the ring-to-ring way, so every level
    // below lifts too, and the path says why.
    assert!(said(Some(Entry3D::Arc)), "the lift for uncut stock is not named");
    // No transition: each level fed the same way, one stepdown apart.
    assert!(!said(None), "a way the level above cut must still stay down");
}

#[test]
fn cut_above_reads_the_first_level_and_a_way_fed_one_stepdown_up() {
    use super::cut_above;
    use crate::cl::Move;
    use crate::geometry::Point3;
    let p = params(None, 4.0, 21.5);
    let (a, e) = (Point2::new(3.0, 35.0), Point2::new(10.0, 12.0));
    let fed = |z: f64| Move::new(MoveKind::Feed, Point3::new(a.x, a.y, z), Point3::new(e.x, e.y, z), Some(1000.0));
    // The first level: 4 mm under the top.
    assert!(cut_above(&p, &[], a, e, 32.5));
    // Nothing above, 8 mm under the top.
    assert!(!cut_above(&p, &[], a, e, 28.5));
    // Fed one stepdown up: the drop is one stepdown.
    assert!(cut_above(&p, &[fed(32.5)], a, e, 28.5));
    // Fed two stepdowns up, or at the same plane, or the other way round.
    assert!(!cut_above(&p, &[fed(36.5)], a, e, 28.5));
    assert!(!cut_above(&p, &[fed(28.5)], a, e, 28.5));
    let back = Move::new(MoveKind::Feed, Point3::new(e.x, e.y, 32.5), Point3::new(a.x, a.y, 32.5), Some(1000.0));
    assert!(!cut_above(&p, &[back], a, e, 28.5));
    // A feed with only one end on the way is another way.
    let other = Point2::new(20.0, 12.0);
    let from_a = Move::new(MoveKind::Feed, Point3::new(a.x, a.y, 32.5), Point3::new(other.x, other.y, 32.5), Some(1000.0));
    let to_e = Move::new(MoveKind::Feed, Point3::new(other.x, other.y, 32.5), Point3::new(e.x, e.y, 32.5), Some(1000.0));
    assert!(!cut_above(&p, &[from_a, to_e], a, e, 28.5));
    // A sloped feed over the way left a wedge of stock, not a floor.
    let sloped = Move::new(MoveKind::Feed, Point3::new(a.x, a.y, 32.5), Point3::new(e.x, e.y, 36.5), Some(1000.0));
    assert!(!cut_above(&p, &[sloped], a, e, 28.5));
    // A rapid over the way cuts nothing.
    let rapid = Move::new(MoveKind::Rapid, Point3::new(a.x, a.y, 32.5), Point3::new(e.x, e.y, 32.5), None);
    assert!(!cut_above(&p, &[rapid], a, e, 28.5));
}
