//! Fixtures that stand on each other (#8329). On the machine nothing hangs
//! in the air: when a block, a vise or a riser under the part is modelled
//! with a gap over the fixture below it, it stands on that fixture, and the
//! lower one is higher than the model shows. Every fixture verdict then read
//! the lower one in the wrong place, so the post is held by name with the
//! distance.
//!
//! Provenance: our own design; a stack of workholding that stands on the
//! machine table is plain shop practice (machine-tool handbooks). The plan
//! overlap is convex clipping (Sutherland and Hodgman, 1974).
//!
//! ## The laws here
//!
//! - **Who is judged.** Each fixture whose plan lies under the stock of the
//!   setup, and each fixture that one of these stands on. A clamp, a jaw
//!   bolted to its vise or plate and a lathe chuck do not stand on what is
//!   under them ([`stands`]). The plan of the whole fixture judges: a base
//!   with a recessed underside has its lowest faces beside the stock box,
//!   yet it stands over the stock.
//! - **Faces, not boxes.** The underside of the upper one is read against the
//!   faces of the lower one that point up, over the area that they share, and
//!   the share must be at least [`MIN_WIDTH`] wide: a sliver of an STL's
//!   rounding is no contact. A stud beside or inside the upper one hides no
//!   gap and makes none.
//! - **The seat, level by level.** The faces that point down are read one
//!   level at a time, from the lowest up: a dowel or a key under the seat is
//!   not the whole underside, and the seat's gap is never hidden by it.
//! - **The lowest one stands on the table.** With no fixture under it there
//!   is no gap to judge.
//! - **One contact carries.** Whether the upper one tips on it is not judged.
//! - **The user's word** ([`GapWord`]) stands for the gap that was shown: this
//!   setup, this lower fixture, this distance. Another gap asks again.
//! - **Every setup**, also one with its own stock, live at the post gate and
//!   never in a stamp, as every workholding law.

use flecs_ecs::prelude::{Entity, World};
use serde::{Deserialize, Serialize};

use crate::accessory::Accessory;
use crate::geometry::{Aabb, Triangle};
use crate::schema::FixtureDef;
use crate::{fixture, model, setup};

/// Two faces nearer than this touch, mm: over file and float dust, under any
/// gap that a modelled height is wrong by.
pub const CONTACT_TOL: f64 = 0.02;
/// Shared areas under this are an edge or a corner, mm^2.
const MIN_AREA: f64 = 1e-6;
/// The narrowest overlap that counts as a contact, mm. The rounding of an
/// STL with 32-bit numbers reaches a few hundredths of a micron at the
/// plate's coordinates, and `MIN_AREA` on a 30 mm side is reached by a
/// overlap of a few hundredths of a nanometre. A sliver of that width is
/// file dust, not a seat (#8329 pre-check C).
const MIN_WIDTH: f64 = 1e-3;
/// The most face pairs one gate run reads.
const PAIR_BUDGET: usize = 40_000_000;

/// The user's word that a gap under a fixture is right.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GapWord {
    pub setup: String,
    /// The fixture under the gap.
    pub over: String,
    /// The distance, mm; `None` when it could not be read.
    pub gap: Option<f64>,
}

impl GapWord {
    /// Is this the word for `now`? The distance may differ by file dust only.
    #[must_use]
    pub fn stands_for(&self, now: &GapWord) -> bool {
        let same = match (self.gap, now.gap) {
            (Some(a), Some(b)) => (a - b).abs() <= 1e-4,
            (None, None) => true,
            _ => false,
        };
        same && self.setup == now.setup && self.over == now.over
    }
}

/// A fixture that stands on nothing, over another one.
#[derive(Clone, Debug, PartialEq)]
pub struct Gap {
    pub fixture: String,
    /// The setup, the fixture under the gap and the distance.
    pub word: GapWord,
    /// The user said that this gap is right.
    pub confirmed: bool,
}

impl Gap {
    #[must_use]
    pub fn text(&self) -> String {
        let low = &self.word.over;
        let setup = if self.word.setup.is_empty() { String::new() } else { format!("setup '{}': ", self.word.setup) };
        match self.word.gap {
            Some(gap) => format!(
                "{setup}fixture '{}' is modelled {gap:.3} mm over fixture '{low}' and stands on nothing - on the machine \
                 it stands on '{low}', so the checks read '{low}' {gap:.3} mm too low; correct the heights, or confirm that the gap is right",
                self.fixture
            ),
            None => format!(
                "{setup}the gap between fixture '{}' and fixture '{low}' could not be judged: the meshes have too many \
                 faces - simplify them, or compare the heights with the machine and confirm the gap",
                self.fixture
            ),
        }
    }
}

type P2 = (f64, f64);

/// One fixture under judgement.
struct Steel {
    name: String,
    def: FixtureDef,
    solid: Aabb,
    /// The faces at its lowest Z, seen from above; its box when it has none.
    under: Vec<[P2; 3]>,
    /// Its faces that point up and that point down.
    up: Vec<Triangle>,
    down: Vec<Triangle>,
}

/// What is under a fixture's underside.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Below {
    Nothing,
    /// It touches, or it reaches into the lower one.
    Carried,
    Gap(f64),
}

/// Does this fixture stand on what is under it? A new accessory decides here.
fn stands(d: &FixtureDef) -> bool {
    d.mod_jaw.is_none()
        && match &d.accessory {
            Some(
                Accessory::StrapClamp { .. }
                | Accessory::SoftJaw { .. }
                | Accessory::ThreeJawChuck(_)
                | Accessory::FourJawChuck(_)
                | Accessory::ColletChuck(_),
            ) => false,
            Some(Accessory::Parallels { .. } | Accessory::Block { .. } | Accessory::StepBlock { .. } | Accessory::RotarySubplate { .. })
            | None => true,
        }
}

/// Twice the signed area of `t` seen from above: over 0 when it points up.
fn plan2(t: &Triangle) -> f64 {
    (t.b.x - t.a.x) * (t.c.y - t.a.y) - (t.c.x - t.a.x) * (t.b.y - t.a.y)
}

/// Six times the signed volume of a mesh: under 0 when it is wound inside out.
fn volume6(tris: &[Triangle]) -> f64 {
    let o = tris.first().map_or((0.0, 0.0, 0.0), |t| (t.a.x, t.a.y, t.a.z));
    tris.iter()
        .map(|t| {
            let [a, b, c] = [t.a, t.b, t.c].map(|p| (p.x - o.0, p.y - o.1, p.z - o.2));
            a.0 * (b.1 * c.2 - b.2 * c.1) - a.1 * (b.0 * c.2 - b.2 * c.0) + a.2 * (b.0 * c.1 - b.1 * c.0)
        })
        .sum()
}

/// A plan triangle with its corners counter-clockwise.
fn ccw(t: &Triangle) -> [P2; 3] {
    let (a, b, c) = ((t.a.x, t.a.y), (t.b.x, t.b.y), (t.c.x, t.c.y));
    if plan2(t) < 0.0 { [a, c, b] } else { [a, b, c] }
}

fn rect(b: &Aabb) -> Vec<[P2; 3]> {
    let (p, q, r, s) = ((b.min.x, b.min.y), (b.max.x, b.min.y), (b.max.x, b.max.y), (b.min.x, b.max.y));
    vec![[p, q, r], [p, r, s]]
}

/// The part of `subject` inside the convex counter-clockwise `clip`.
fn clip(subject: &[P2], clip: &[P2; 3]) -> Vec<P2> {
    let mut out = subject.to_vec();
    for k in 0..3 {
        let (a, b) = (clip[k], clip[(k + 1) % 3]);
        let side = |p: P2| (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
        let from = std::mem::take(&mut out);
        for (i, &p) in from.iter().enumerate() {
            let q = from[(i + 1) % from.len()];
            let (sp, sq) = (side(p), side(q));
            if sp >= 0.0 {
                out.push(p);
            }
            if (sp > 0.0 && sq < 0.0) || (sp < 0.0 && sq > 0.0) {
                let f = sp / (sp - sq);
                out.push((p.0 + f * (q.0 - p.0), p.1 + f * (q.1 - p.1)));
            }
        }
    }
    out
}

fn area(p: &[P2]) -> f64 {
    let twice: f64 = p.iter().zip(p.iter().cycle().skip(1)).map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum();
    0.5 * twice.abs()
}

/// Is this overlap at least [`MIN_WIDTH`] wide? The narrower side of the
/// region's box is its width: a sliver along one side is no seat.
fn wide_enough(p: &[P2]) -> bool {
    let mut lo = (f64::INFINITY, f64::INFINITY);
    let mut hi = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    for q in p {
        lo = (lo.0.min(q.0), lo.1.min(q.1));
        hi = (hi.0.max(q.0), hi.1.max(q.1));
    }
    (hi.0 - lo.0).min(hi.1 - lo.1) > MIN_WIDTH
}

fn boxes_apart(a: &[P2; 3], b: &[P2; 3]) -> bool {
    let lo = |t: &[P2; 3], f: fn(&P2) -> f64| t.iter().map(f).fold(f64::INFINITY, f64::min);
    let hi = |t: &[P2; 3], f: fn(&P2) -> f64| t.iter().map(f).fold(f64::NEG_INFINITY, f64::max);
    lo(a, |p| p.0) >= hi(b, |p| p.0) || lo(b, |p| p.0) >= hi(a, |p| p.0) || lo(a, |p| p.1) >= hi(b, |p| p.1) || lo(b, |p| p.1) >= hi(a, |p| p.1)
}

/// Do two boxes lie over each other, seen from above?
fn over(a: &Aabb, b: &Aabb) -> bool {
    a.min.x < b.max.x && a.max.x > b.min.x && a.min.y < b.max.y && a.max.y > b.min.y
}

impl Steel {
    fn read(world: &World, name: String, e: &Entity) -> Option<Self> {
        let def = fixture::def_of(world, e)?;
        let solid = model::entity_world_aabb(world, e)?;
        let mut all = model::world_facets(world, e)?;
        all.retain(|t| [t.a, t.b, t.c].iter().all(|p| p.is_finite()));
        let out = if volume6(&all) < 0.0 { -1.0 } else { 1.0 };
        let floor = solid.min.z + CONTACT_TOL;
        let flat = |t: &&Triangle| [t.a, t.b, t.c].iter().all(|p| p.z <= floor) && plan2(t).abs() > MIN_AREA;
        let mut under: Vec<[P2; 3]> = all.iter().filter(flat).map(ccw).collect();
        if under.is_empty() {
            under = rect(&solid); // a bar on its side, or a tilted one
        }
        let up = all.iter().filter(|t| out * plan2(t) > MIN_AREA).copied().collect();
        let down = all.iter().filter(|t| out * plan2(t) < -MIN_AREA).copied().collect();
        Some(Self { name, def, solid, under, up, down })
    }

    /// Is its underside under the stock? Who is judged reads the plan of the
    /// whole fixture (#8329 pre-check A): a base with a recessed underside
    /// has its lowest faces beside the stock box, yet it stands over the
    /// stock. `under` keeps the distance.
    fn under_stock(&self, stock: &Aabb) -> bool {
        let plan = rect(stock);
        self.solid.min.z < stock.max.z
            && rect(&self.solid).iter().any(|u| plan.iter().any(|s| area(&clip(u, s)) > MIN_AREA))
    }

    /// Its faces that point down, grouped by their Z from the lowest: the
    /// seat, and any dowel or key that hangs under it (#8329 pre-check B).
    fn levels(&self) -> Vec<(f64, Vec<[P2; 3]>)> {
        let mut by_z: Vec<(f64, &Triangle)> = self.down.iter().map(|t| (t.a.z.min(t.b.z).min(t.c.z), t)).collect();
        by_z.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut levels: Vec<(f64, Vec<[P2; 3]>)> = Vec::new();
        for (z, t) in by_z {
            match levels.last_mut() {
                Some((lz, boxes)) if z <= *lz + CONTACT_TOL => boxes.push(ccw(t)),
                _ => levels.push((z, vec![ccw(t)])),
            }
        }
        levels
    }

    /// The highest Z of each face of `faces` over the boxes `boxes`, one by
    /// one; `None` when the budget is spent. A share that is an edge, a
    /// corner or a sliver narrower than [`MIN_WIDTH`] is no contact.
    fn meet_at(&self, faces: &[Triangle], boxes: &[[P2; 3]], pairs: &mut usize, mut visit: impl FnMut(f64)) -> Option<()> {
        let plan = |t: &&Triangle| {
            let (x, y) = ([t.a.x, t.b.x, t.c.x], [t.a.y, t.b.y, t.c.y]);
            let (lo, hi) = (|v: [f64; 3]| v[0].min(v[1]).min(v[2]), |v: [f64; 3]| v[0].max(v[1]).max(v[2]));
            lo(x) < self.solid.max.x && hi(x) > self.solid.min.x && lo(y) < self.solid.max.y && hi(y) > self.solid.min.y
        };
        for t in faces.iter().filter(plan) {
            *pairs = pairs.checked_sub(boxes.len())?;
            let (flat, turn) = (ccw(t), plan2(t));
            for u in boxes.iter().filter(|u| !boxes_apart(u, &flat)) {
                let shared = clip(u, &flat);
                if area(&shared) <= MIN_AREA || !wide_enough(&shared) {
                    continue;
                }
                let z = |p: &P2| {
                    let v = ((p.0 - t.a.x) * (t.c.y - t.a.y) - (t.c.x - t.a.x) * (p.1 - t.a.y)) / turn;
                    let w = ((t.b.x - t.a.x) * (p.1 - t.a.y) - (p.0 - t.a.x) * (t.b.y - t.a.y)) / turn;
                    t.a.z + v * (t.b.z - t.a.z) + w * (t.c.z - t.a.z)
                };
                visit(shared.iter().map(z).fold(f64::NEG_INFINITY, f64::max));
            }
        }
        Some(())
    }

    /// The highest Z of each face of `faces` over the underside, one by one.
    fn meet(&self, faces: &[Triangle], pairs: &mut usize, visit: impl FnMut(f64)) -> Option<()> {
        self.meet_at(faces, &self.under, pairs, visit)
    }

    /// What `low` is to this fixture; `None` when the budget is spent.
    fn on(&self, low: &Steel, pairs: &mut usize) -> Option<Below> {
        let floor = self.solid.min.z;
        if !over(&self.solid, &low.solid) || low.solid.min.z >= floor {
            return Some(Below::Nothing);
        }
        // #8329 pre-check B: the seat is not only the lowest faces. A dowel
        // or a key under the seat is the lowest, and reading it alone answers
        // Carried when it reaches into a plate without a bore, and Nothing
        // when it passes a through bore, and both hide the seat's gap. Each
        // level of the faces that point down is read against the faces under
        // it, from the lowest up; the first level with a face up under it
        // decides, and a level that nothing supports is passed over.
        for (z, boxes) in self.levels() {
            let mut near = None::<f64>;
            self.meet_at(&low.up, &boxes, pairs, |v| {
                if v <= z + CONTACT_TOL {
                    near = Some(near.map_or(v, |n| n.max(v)));
                }
            })?;
            if let Some(v) = near {
                return Some(if z - v <= CONTACT_TOL { Below::Carried } else { Below::Gap(z - v) });
            }
        }
        // No level has a face up under it: it reaches into the lower one, or
        // hangs beside it. The lowest faces carry the old reading.
        let (mut near, mut above) = (None::<f64>, false);
        self.meet(&low.up, pairs, |z| {
            if z > floor + CONTACT_TOL {
                above = true;
            } else {
                near = Some(near.map_or(z, |n| n.max(z)));
            }
        })?;
        if let Some(z) = near {
            return Some(if floor - z <= CONTACT_TOL { Below::Carried } else { Below::Gap(floor - z) });
        }
        let mut below = false;
        self.meet(&low.down, pairs, |z| below |= z < floor)?;
        Some(if above && below { Below::Carried } else { Below::Nothing })
    }
}

/// Each gap of one setup, from the part down.
fn of_setup(world: &World, name: &str, declared: Option<&str>, pairs: &mut usize) -> Vec<Gap> {
    let Some(stock) = model::stock_world_aabb_for(world, declared) else { return Vec::new() };
    let all: Vec<Steel> = fixture::tagged(world, declared).into_iter().filter_map(|(n, e)| Steel::read(world, n, &e)).collect();
    let mut out = Vec::new();
    let mut todo: Vec<usize> = (0..all.len()).filter(|&i| all[i].under_stock(&stock)).collect();
    let mut next = 0;
    while let Some(&i) = todo.get(next) {
        next += 1;
        let top = &all[i];
        if !stands(&top.def) {
            continue;
        }
        let (mut carried, mut nearest, mut unread) = (Vec::new(), None::<(usize, f64)>, None);
        for (k, low) in all.iter().enumerate().filter(|(k, _)| *k != i) {
            match top.on(low, pairs) {
                None => unread = unread.or(Some(k)),
                Some(Below::Nothing) => {}
                Some(Below::Carried) => carried.push(k),
                Some(Below::Gap(g)) if nearest.is_none_or(|(_, n)| g < n) => nearest = Some((k, g)),
                Some(Below::Gap(_)) => {}
            }
        }
        let found = match (carried.is_empty(), unread, nearest) {
            (false, _, _) => None,
            (true, Some(k), _) => Some((k, None)),
            (true, None, n) => n.map(|(k, g)| (k, Some(g))),
        };
        if let Some((k, gap)) = found {
            let word = GapWord { setup: name.to_owned(), over: all[k].name.clone(), gap };
            let confirmed = top.def.gap_word.as_ref().is_some_and(|said| said.stands_for(&word));
            out.push(Gap { fixture: top.name.clone(), word, confirmed });
            carried.push(k);
        }
        for k in carried {
            if !todo.contains(&k) {
                todo.push(k);
            }
        }
    }
    out
}

/// Each gap in the setups that the program cuts in, the confirmed ones too.
#[must_use]
pub fn gaps(world: &World) -> Vec<Gap> {
    let (mut out, mut seen, mut pairs) = (Vec::new(), Vec::new(), PAIR_BUDGET);
    for (_, e) in setup::operation_order(world) {
        let Some(op) = model::operation_of(world, &e) else { continue };
        let here = setup::effective(world, op.setup.as_deref());
        if !seen.contains(&here) {
            out.extend(of_setup(world, here.as_deref().unwrap_or_default(), op.setup.as_deref(), &mut pairs));
            seen.push(here);
        }
    }
    out
}

/// The gate's clause: one problem for each gap that nobody confirmed.
#[must_use]
pub fn stack_problems(world: &World) -> Vec<String> {
    gaps(world).iter().filter(|g| !g.confirmed).map(Gap::text).collect()
}
