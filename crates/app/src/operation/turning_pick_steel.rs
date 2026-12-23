//! Turning pick links against the setup's fixtures and chuck, and (#8352)
//! the cutting footprint on every move of a turning op.
//! Provenance: the existing lathe insert footprints, bore spans and continuous holder/steel intersection law.
//!
//! ## The laws here
//!
//! - **The footprint is judged, not the path point** (#8352). A turning
//!   path is the nose centre; the steel a cut meets stands up to a nose
//!   radius below it. Each move's meridian pieces carry the tool's
//!   cutting footprint ([`tool_bands`]: the nose box, a boring bar's head
//!   and shank) against each fixture box, with or without a modelled
//!   holder body (the body law leaves the insert zone out).
//! - **Turning steel is revolved.** A jaw or a block that turns with the
//!   part is read as its revolved envelope, so a box at any angle about
//!   the spindle is seen; standing steel is read where it stands.
//! - **Additive only.** These hits join the upright tool law's; they
//!   never take one away. A move outside the turning plane is refused by
//!   name, never read as clear.

use camcraft_tools::lathe_holder::Reach;

use crate::cl::{MoveKind, Toolpath};
use crate::fixture::FixtureBox;
use crate::geometry::Triangle;
use crate::tools::{Tool, ToolKind};
use crate::turning::profile::Frame;
use crate::verify::{FixturePart, Warning};

use super::kinds::Section;
use super::turning_holder::pieces_of;
use super::turning_holder_steel::{meets, read, Steel};
use super::OpParams;
use super::turning_pick_verdict::{Links, picks};
use super::turning_rapids::SignedMeridian;

/// A conservative box around the full cutting profile in the tool frame.
/// On a boring bar the head and the shank also extend up the bore from
/// the nose. The holder, if modelled, has its own independent steel check.
fn tool_bands(tool: &Tool) -> Result<Vec<(f64, f64, Reach, FixturePart)>, String> {
    let profile = crate::stock_sim::lathe::profile_of(tool).ok_or("no turning tool profile")?;
    let (outline, round) = profile.swept_outline(0.0, 0.0, 0.0, 0.0).map_err(|e| e.to_string())?;
    let span = |axis: usize| {
        outline.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
            (lo.min(p[axis] - round), hi.max(p[axis] + round))
        })
    };
    let reach = |(x_lo, x_hi), half| Reach {
        x_lo,
        x_hi,
        y_lo: 0.0,
        y_hi: half,
    };
    let (lo, hi) = span(1);
    let lateral = if tool.kind == ToolKind::Bore {
        tool.nose_radius
    } else {
        tool.diameter.max(tool.width) * 0.5
    };
    let mut bands = vec![(lo, hi, reach(span(0), lateral), FixturePart::Flute)];
    if tool.kind == ToolKind::Bore {
        let [head, shank] = crate::turning::bar_spans(tool.diameter, tool.shank_d);
        bands.push((
            0.0,
            tool.flute_len,
            reach(head, tool.diameter * 0.5),
            FixturePart::Flute,
        ));
        bands.push((
            tool.flute_len,
            tool.flute_len + tool.shank_len,
            reach(shank, tool.shank_d * 0.5),
            FixturePart::Shank,
        ));
    }
    Ok(bands)
}

pub(super) fn hits(
    params: &OpParams,
    path: &Toolpath,
    part: &[Triangle],
    tool: &Tool,
    (turning, fixed): (&[FixtureBox], &[FixtureBox]),
) -> Result<Vec<Warning>, String> {
    if (turning.is_empty() && fixed.is_empty()) || picks(params).is_none() {
        return Ok(Vec::new());
    }
    let frame = Frame::about(part).map_err(|e| e.to_string())?;
    let links = Links::of(params, path, &frame).ok_or("no turning pick path to check against the fixtures")?;
    let sm = SignedMeridian::of(&frame, path);
    let boxes = turning
        .iter()
        .map(|b| (b, true))
        .chain(fixed.iter().map(|b| (b, false)));
    let steel = boxes
        .map(|(b, turns)| {
            read(&sm, b, turns, super::GOUGE_TOL, 1.0)
                .map(|st| (st, turns))
                .ok_or("the fixture box is not finite")
        })
        .collect::<Result<Vec<_>, _>>()?;
    let bands = tool_bands(tool)?;
    let mut hits = Vec::new();
    for (i, m) in path.moves.iter().enumerate().filter(|(i, _)| links.role(*i).is_some()) {
        if m.arc.is_some() || !sm.in_plane(m.from, super::Z_TOL) || !sm.in_plane(m.to, super::Z_TOL) {
            return Err("cannot check a turning pick link outside the straight meridian path".into());
        }
        if let Some(band) = struck_band(tool, &bands, &steel, sm.sr(m.from), sm.sr(m.to)) {
            hits.push(Warning::FixtureHit { at: i, fixture_part: part_on(band, m.kind) });
        }
    }
    Ok(hits)
}

/// The first band of `bands` whose span meets a box of `steel` while the
/// tip runs straight from `p` to `q` (station, signed radius).
fn struck_band(
    tool: &Tool,
    bands: &[(f64, f64, Reach, FixturePart)],
    steel: &[(Steel, bool)],
    p: (f64, f64),
    q: (f64, f64),
) -> Option<FixturePart> {
    bands.iter().find(|(z0, z1, reach, _)| {
        steel.iter().any(|(st, turns)| {
            // A circular boring bar's full signed diameter already gives
            // both extreme radii against spinning steel.
            let revolved = Reach { y_hi: 0.0, ..*reach };
            let band = if *turns && tool.kind == ToolKind::Bore {
                &revolved
            } else {
                reach
            };
            meets(p, q, *z0, *z1, band, st)
        })
    }).map(|b| b.3)
}

/// A flute hit on a rapid is named as the rapid's.
fn part_on(band: FixturePart, kind: MoveKind) -> FixturePart {
    if band == FixturePart::Flute && kind == MoveKind::Rapid {
        FixturePart::Rapid
    } else {
        band
    }
}

/// #8352: the cutting footprint of `tool` on every move of the turning
/// op `params`, against `turning` (revolved) and `fixed` (standing)
/// steel grown by the gouge tolerance: one hit per move, named on the
/// band that struck. Nothing outside the turning section, with no steel,
/// or for a tool that is no turning steel (the upright tool law judges
/// that one); refuses by name a path that cannot be read in the meridian.
pub(super) fn footprint_hits(
    params: &OpParams,
    path: &Toolpath,
    part: &[Triangle],
    tool: &Tool,
    (turning, fixed): (&[FixtureBox], &[FixtureBox]),
) -> Result<Vec<Warning>, String> {
    if params.kind().info().section != Section::Turning
        || (turning.is_empty() && fixed.is_empty())
        || crate::stock_sim::lathe::profile_of(tool).is_none()
    {
        return Ok(Vec::new());
    }
    let unjudged = |why: String| format!("the turning tool's cutting footprint cannot be judged against the fixtures: {why}");
    let frame = Frame::about(part).map_err(|e| unjudged(format!("no spindle fits the part ({e})")))?;
    let sm = SignedMeridian::of(&frame, path);
    let mut steel = Vec::with_capacity(turning.len() + fixed.len());
    for (b, turns) in turning.iter().map(|b| (b, true)).chain(fixed.iter().map(|b| (b, false))) {
        steel.push((read(&sm, b, turns, super::GOUGE_TOL, 1.0).ok_or_else(|| unjudged("a fixture box is not finite".into()))?, turns));
    }
    let bands = tool_bands(tool).map_err(unjudged)?;
    let mut hits = Vec::new();
    for (i, m) in path.moves.iter().enumerate() {
        let (pieces, round) = pieces_of(m, &sm, super::Z_TOL).ok_or_else(|| unjudged(format!("move {i} leaves the turning plane")))?;
        // A round arc about the axis (a thread's half-turn) rides one
        // radius; its ends stand on both sides by construction.
        let on_side = |(s, r): (f64, f64)| if round { (s, r.abs()) } else { (s, r) };
        let struck = pieces.into_iter().map(|(p, q)| (on_side(p), on_side(q))).filter(|&(p, q)| [p.0, p.1, q.0, q.1].iter().all(|v| v.is_finite())).find_map(|(p, q)| struck_band(tool, &bands, &steel, p, q));
        if let Some(band) = struck {
            hits.push(Warning::FixtureHit { at: i, fixture_part: part_on(band, m.kind) });
        }
    }
    Ok(hits)
}

/// The pick links' hits ([`hits`]) and the footprint's on every move
/// ([`footprint_hits`], #8352), each move and band once: generation's
/// call.
pub(super) fn pick_and_footprint_hits(
    params: &OpParams,
    path: &Toolpath,
    part: &[Triangle],
    tool: &Tool,
    steel: (&[FixtureBox], &[FixtureBox]),
) -> Result<Vec<Warning>, String> {
    let mut out = hits(params, path, part, tool, steel)?;
    for w in footprint_hits(params, path, part, tool, steel)? {
        if !out.contains(&w) {
            out.push(w);
        }
    }
    Ok(out)
}

/// [`footprint_hits`] at the post gate (`fixture_struck::op_hits`): the
/// op's part read as generation reads it, the steel as it stands now.
pub(crate) fn lathe_footprint_steel_hits(
    world: &flecs_ecs::prelude::World,
    op: &crate::schema::Operation,
    path: &Toolpath,
    tool: &Tool,
    steel: (&[FixtureBox], &[FixtureBox]),
) -> Result<Vec<Warning>, String> {
    if op.params.kind().info().section != Section::Turning || (steel.0.is_empty() && steel.1.is_empty()) {
        return Ok(Vec::new());
    }
    let part = super::material_of(world, op.setup.as_deref(), &op.src)
        .map_err(|e| format!("the turning tool's cutting footprint cannot be judged against the fixtures: {e}"))?;
    footprint_hits(&op.params, path, &part.facets, tool, steel)
}

/// The same check against live fixtures at post time: their placement can
/// change while the generated toolpath remains current.
pub(crate) fn picked_tool_steel_hits(
    world: &flecs_ecs::prelude::World,
    op: &crate::schema::Operation,
    path: &Toolpath,
    tool: &Tool,
    steel: (&[FixtureBox], &[FixtureBox]),
) -> Result<Vec<Warning>, String> {
    if picks(&op.params).is_none() || (steel.0.is_empty() && steel.1.is_empty()) {
        return Ok(Vec::new());
    }
    let part = super::material_of(world, op.setup.as_deref(), &op.src).map_err(|e| e.to_string())?;
    hits(&op.params, path, &part.facets, tool, steel)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cl::PathBuilder;
    use crate::geometry::Point3;
    use crate::operation::Height;
    use crate::path_picks::{PathPick, PathPicks};

    fn insert() -> Tool {
        crate::tools::catalog().into_iter().find(|(name, _)| *name == "TN-1600-0R8").unwrap().1
    }

    fn finish() -> OpParams {
        OpParams::ProfileFinish {
            tolerance: 0.05,
            clearance_z: Height::fixed(60.0),
            top_z: Height::fixed(40.0),
            bottom_z: Height::fixed(0.0),
            feed: 150.0,
            plunge_feed: 80.0,
            picks: Default::default(),
        }
    }

    /// A jaw box radially `r0..r1` on the tool's side (`side` 1) or the
    /// far side (-1), stations `s0..s1`, 5 mm either side of the plane.
    fn jaw(f: &Frame, side: f64, (r0, r1): (f64, f64), (s0, s1): (f64, f64)) -> FixtureBox {
        let o = f.point(0.0, 0.0);
        let u = f.point(1.0, 0.0);
        let a = f.point(0.0, 1.0);
        let (u, a) = ([u.x - o.x, u.y - o.y, u.z - o.z], [a.x - o.x, a.y - o.y, a.z - o.z]);
        let n = [u[1] * a[2] - u[2] * a[1], u[2] * a[0] - u[0] * a[2], u[0] * a[1] - u[1] * a[0]];
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for k in 0..8 {
            let (r, s, w) = (if k & 1 == 0 { r0 } else { r1 }, if k & 2 == 0 { s0 } else { s1 }, if k & 4 == 0 { -5.0 } else { 5.0 });
            let p = f.point(side * r, s);
            let q = [p.x + n[0] * w, p.y + n[1] * w, p.z + n[2] * w];
            for j in 0..3 {
                lo[j] = lo[j].min(q[j]);
                hi[j] = hi[j].max(q[j]);
            }
        }
        FixtureBox { min: Point3::new(lo[0], lo[1], lo[2]), max: Point3::new(hi[0], hi[1], hi[2]) }
    }

    #[test]
    fn the_footprint_reaches_a_nose_radius_below_the_path_and_revolves_turning_steel() {
        // #8352: a rapid down to the nose centre at station 5 (nose 0.8,
        // so its lowest point at 4.2), then a feed in.
        let part = crate::geometry::cylinder(40.0, 100.0, 32);
        let f = Frame::about(&part.facets).unwrap();
        let mut b = PathBuilder::new(f.point(26.6, 60.0));
        b.push(MoveKind::Rapid, f.point(26.6, 5.0), None);
        b.push(MoveKind::Feed, f.point(20.5, 5.0), Some(150.0));
        let path = b.finish();
        let (tool, p) = (insert(), finish());
        let run = |turning: &[FixtureBox], fixed: &[FixtureBox]| footprint_hits(&p, &path, &part.facets, &tool, (turning, fixed)).unwrap();
        // Both moves sweep the nose band: the rapid named as a rapid.
        let struck = vec![
            Warning::FixtureHit { at: 0, fixture_part: FixturePart::Rapid },
            Warning::FixtureHit { at: 1, fixture_part: FixturePart::Flute },
        ];
        // Jaws r 22..34 ending at station 4.5: under the centre, inside the nose.
        let near = jaw(&f, 1.0, (22.0, 34.0), (-20.0, 4.5));
        assert_eq!(run(&[near], &[]), struck);
        // Ending at 4.1: clear of the nose's lowest point.
        assert!(run(&[jaw(&f, 1.0, (22.0, 34.0), (-20.0, 4.1))], &[]).is_empty());
        // The same jaws on the far side: struck while they turn with the
        // part, clear when they stand.
        let far = jaw(&f, -1.0, (22.0, 34.0), (-20.0, 4.5));
        assert_eq!(run(&[far], &[]), struck);
        assert!(run(&[], &[far]).is_empty());
        assert_eq!(run(&[], &[near]), struck);
        // A move off the turning plane is refused by name.
        let mut b = PathBuilder::new(f.point(26.6, 60.0));
        b.push(MoveKind::Rapid, Point3::new(f.point(26.6, 5.0).x + 3.0, f.point(26.6, 5.0).y + 3.0, f.point(26.6, 5.0).z), None);
        let off = b.finish();
        let e = footprint_hits(&p, &off, &part.facets, &tool, (&[near], &[])).unwrap_err();
        assert!(e.contains("move 0 leaves the turning plane"), "{e}");
    }

    #[test]
    fn the_centred_boring_bar_clears_a_spinning_jaw_outside_its_circular_reach() {
        let part = crate::geometry::cylinder(20.0, 100.0, 32);
        let f = Frame::about(&part.facets).unwrap();
        let centre = 4.8;
        let at = |r, z| f.point(r, f.station_of(z));
        let mut b = PathBuilder::new(at(centre, 60.0));
        b.push(MoveKind::Rapid, at(centre, 20.0), None);
        b.push(MoveKind::Feed, at(centre, 0.0), Some(40.0));
        b.push(MoveKind::Feed, at(5.6, 0.0), Some(40.0));
        let path = b.finish();
        let start = PathPick {
            xy: crate::geo2d::Point2::new(centre, 0.0),
            z: Some(20.0),
        };
        let p = OpParams::BoringTurning {
            feed: 120.0,
            plunge_feed: 40.0,
            tolerance: 0.05,
            clearance_z: Height::fixed(60.0),
            bottom_z: Height::fixed(0.0),
            top_z: Height::fixed(40.0),
            picks: PathPicks {
                start: vec![start],
                exit: vec![], tabs: Vec::new(),
            },
        };
        let bar = crate::tools::catalog()
            .into_iter()
            .find(|(name, _)| *name == "BR-1000")
            .unwrap()
            .1;
        let jaw = |r| FixtureBox {
            min: Point3::new(r, -0.05, 5.0),
            max: Point3::new(r + 0.2, 0.05, 6.0),
        };
        assert!(
            hits(&p, &path, &part.facets, &bar, (&[jaw(5.6)], &[]))
                .unwrap()
                .is_empty()
        );
        assert!(
            !hits(&p, &path, &part.facets, &bar, (&[jaw(5.0)], &[]))
                .unwrap()
                .is_empty()
        );
    }
}
