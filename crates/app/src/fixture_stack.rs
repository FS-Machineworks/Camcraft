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
//! - **Who is judged.** Each fixture whose underside lies under the plan of
//!   the stock, or that has a face pointing down at or below the stock's
//!   bottom under that plan, and each fixture that one of these stands on. A
//!   clamp, a jaw bolted to its vise or plate and a lathe chuck do not stand
//!   on what is under them ([`stands`]). A base with a recessed underside has
//!   its lowest faces beside the stock box, yet its recess ceiling points
//!   down under the stock, and the fixture is judged.
//! - **Faces, not boxes.** Every face that points down is read against every
//!   face of the lower one that points up, over the area that they share, and
//!   the share must be at least 0.001 mm wide: a sliver of an STL's rounding
//!   is no contact. A stud beside or inside the upper one hides no gap and
//!   makes none.
//! - **Only a seat carries.** A seat is a pair of faces that are almost
//!   parallel ([`SEAT_LEAN`]). Contact within [`CONTACT_TOL`] carries; else the
//!   smallest distance of the seats is the gap. The rule reads planes, not the
//!   size of a triangle, so the verdict does not turn with the mesh.
//! - **A steep pair is no seat.** Its distance counts only when no seat was
//!   read and nothing touches on a line: a round bar over a low plate.
//! - **A face that only reaches into the lower one** is no contact and makes
//!   no gap of its own: a dowel in a blind bore reads the seat's gap, not the
//!   distance to the bore floor (#8329 pre-check B).
//! - **What stands over a fixture does not carry it** (`Steel::stands_over`).
//! - **The budget clears nothing.** Each fixture that was not read is named.
//! - **The lowest one stands on the table.** With no fixture under it there
//!   is no gap to judge.
//! - **One contact carries.** Whether the upper one tips on it is not judged.
//! - **The user's word** ([`GapWord`]) stands for the gap that was shown: this
//!   setup, this lower fixture, this distance, and the fixtures that were not
//!   read. Another gap asks again.
//! - **Every setup**, also one with its own stock, live at the post gate and
//!   never in a stamp, as every workholding law.

use flecs_ecs::prelude::{Entity, World};
use serde::{Deserialize, Serialize};

use crate::accessory::Accessory;
use crate::geometry::{Aabb, Triangle};
use crate::schema::FixtureDef;
use crate::{fixture, model, setup};

mod plan;
use plan::{Face, MIN_AREA, P2, area, ccw, clip, over, plan2, rect, volume6};

/// Two faces nearer than this touch, mm: over file and float dust, under any
/// gap that a modelled height is wrong by.
pub const CONTACT_TOL: f64 = 0.02;
/// Two faces are a seat when the distance between them changes by no more
/// than this, mm for each mm (0.6 degrees). A contact within [`CONTACT_TOL`]
/// is then a strip of 2 mm or more, however the faces are cut into triangles;
/// a steeper one is a line.
const SEAT_LEAN: f64 = 0.01;
/// The most face pairs one gate run reads.
const PAIR_BUDGET: usize = 40_000_000;

/// The user's word that a gap under a fixture is right.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GapWord {
    pub setup: String,
    /// The fixture under the gap.
    pub over: String,
    /// The distance, mm; `None` when no gap was measured.
    pub gap: Option<f64>,
    /// Each lower fixture that the face budget did not read, by name.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unread: Vec<String>,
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
        same && self.setup == now.setup && self.over == now.over && self.unread == now.unread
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
        let not_read = match self.word.unread.as_slice() {
            [] => None,
            [one] => Some(format!("the gap between fixture '{}' and fixture '{one}'", self.fixture)),
            many => Some(format!("the gaps between fixture '{}' and the fixtures '{}'", self.fixture, many.join("', '"))),
        }
        .map(|what| {
            format!(
                "{what} could not be judged: the meshes have too many faces - simplify them, or compare the heights with \
                 the machine and confirm the gap"
            )
        });
        let measured = self.word.gap.map(|gap| {
            format!(
                "fixture '{}' is modelled {gap:.3} mm over fixture '{low}' and stands on nothing - on the machine \
                 it stands on '{low}', so the checks read '{low}' {gap:.3} mm too low; correct the heights, or confirm that the gap is right",
                self.fixture
            )
        });
        format!("{setup}{}", [measured, not_read].into_iter().flatten().collect::<Vec<_>>().join("; also "))
    }
}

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
    /// It touches.
    Carried,
    /// It reaches into the lower one, or touches it on a line only: no seat
    /// and no gap of its own, but what is under the lower one is judged.
    Into,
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

    /// Is a face that points down under the stock? Who is judged reads the
    /// faces, not the box of the whole fixture (#8329 pre-check A): a base
    /// with a recessed underside has its lowest faces beside the stock box,
    /// yet its recess ceiling points down under the stock and the fixture
    /// stands over it. `under` keeps the distance of the lowest faces.
    fn under_stock(&self, stock: &Aabb) -> bool {
        let plan = rect(stock);
        let covers = |u: &[P2; 3]| plan.iter().any(|s| area(&clip(u, s)) > MIN_AREA);
        let low = |t: &&Triangle| [t.a, t.b, t.c].iter().all(|p| p.z <= stock.min.z + CONTACT_TOL);
        self.solid.min.z < stock.max.z
            && (self.under.iter().any(covers) || self.down.iter().filter(low).any(|t| covers(&ccw(t))))
    }

    /// What `low` is to this fixture; `None` when the budget is spent. Every
    /// face that points down is read against every face of `low` that points
    /// up under it (pre-check B): the nearest distance decides, and contact
    /// within [`CONTACT_TOL`] carries. Only two faces that are almost parallel
    /// ([`SEAT_LEAN`]) are a seat: they carry, or their distance is the gap. The
    /// distance of a steeper pair counts only when no seat was read and nothing
    /// touches on a line (a round bar). A face that only reaches into `low`
    /// makes no gap of its own: a dowel in a blind bore reads the seat's gap,
    /// not the distance to the bore floor (B3).
    fn on(&self, low: &Steel, pairs: &mut usize) -> Option<Below> {
        let seat = self.down.iter().flat_map(|t| [t.a.z, t.b.z, t.c.z]).fold(self.solid.min.z, f64::max);
        if !over(&self.solid, &low.solid) || low.solid.min.z >= seat {
            return Some(Below::Nothing);
        }
        let stands_here = low.stands_over(self, pairs)?;
        let down: Vec<Face> = self.down.iter().map(Face::new).collect();
        let least = |old: Option<f64>, gap: f64| Some(old.map_or(gap, |n| n.min(gap)));
        let (mut seat_gap, mut steep_gap, mut line, mut into) = (None, None, false, false);
        for t in &low.up {
            *pairs = pairs.checked_sub(down.len())?;
            let top = Face::new(t);
            for d in &down {
                let Some((gap, far)) = d.heights_over(&top) else { continue };
                let touches = gap <= CONTACT_TOL && far >= -CONTACT_TOL;
                let seats = d.lean(&top) <= SEAT_LEAN;
                if stands_here {
                    into |= gap <= CONTACT_TOL;
                } else if touches && seats {
                    return Some(Below::Carried);
                } else if gap <= CONTACT_TOL {
                    line |= touches;
                    into = true;
                } else if seats {
                    seat_gap = least(seat_gap, gap);
                } else {
                    steep_gap = least(steep_gap, gap);
                }
            }
        }
        // `low` joins the chain also when it is touched on a line or reached
        // into only: the gap under it must be read.
        Some(match seat_gap.or(steep_gap.filter(|_| !line)) {
            Some(gap) => Below::Gap(gap),
            None if into => Below::Into,
            None => Below::Nothing,
        })
    }

    /// Does this fixture stand over `under`, so that it is not what carries it?
    /// A pallet touches the undercut flanks of its dovetail base, and a mutual
    /// carry must never clear both. It starts higher and ends higher, and a face
    /// of it that points down lies over one of `under` that points up. A plate
    /// round a pin of its base does not end higher, and a plate with a tall stud
    /// has nothing over the base. `None` when the budget is spent.
    fn stands_over(&self, under: &Steel, pairs: &mut usize) -> Option<bool> {
        let (me, it) = (&self.solid, &under.solid);
        if me.min.z <= it.min.z + CONTACT_TOL || me.max.z <= it.max.z + CONTACT_TOL {
            return Some(false);
        }
        let down: Vec<Face> = self.down.iter().map(Face::new).collect();
        for t in &under.up {
            *pairs = pairs.checked_sub(down.len())?;
            let top = Face::new(t);
            if down.iter().any(|d| d.heights_over(&top).is_some_and(|(gap, _)| gap >= -CONTACT_TOL)) {
                return Some(true);
            }
        }
        Some(false)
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
        let (mut carried, mut nearest, mut unread, mut into) = (Vec::new(), None::<(usize, f64)>, Vec::new(), Vec::new());
        for (k, low) in all.iter().enumerate().filter(|(k, _)| *k != i) {
            match top.on(low, pairs) {
                None => unread.push(k),
                Some(Below::Nothing) => {}
                Some(Below::Carried) => carried.push(k),
                Some(Below::Into) => into.push(k),
                Some(Below::Gap(g)) if nearest.is_none_or(|(_, n)| g < n) => nearest = Some((k, g)),
                Some(Below::Gap(_)) => {}
            }
        }
        // A carrier answers for the gaps that were read, never for a fixture
        // that was not: each of those is named, so one word covers no other.
        let nearest = nearest.filter(|_| carried.is_empty());
        if let Some(k) = nearest.map(|(k, _)| k).or(unread.first().copied()) {
            let names = unread.iter().map(|&u| all[u].name.clone()).collect();
            let word = GapWord { setup: name.to_owned(), over: all[k].name.clone(), gap: nearest.map(|(_, g)| g), unread: names };
            let confirmed = top.def.gap_word.as_ref().is_some_and(|said| said.stands_for(&word));
            out.push(Gap { fixture: top.name.clone(), word, confirmed });
            carried.push(k);
        }
        // One that only reaches into a lower one, or touches it on a line,
        // makes no hold of its own: the lower one's gap is judged.
        for k in carried.into_iter().chain(unread).chain(into) {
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
