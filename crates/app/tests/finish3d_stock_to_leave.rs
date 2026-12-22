//! #8072: 3D Finish stock to leave with a ball-nose. The path planned for
//! the ball grown by `s` keeps the real ball `s` off the model: measured
//! by the exact distance of the path's ball centres to the model facets,
//! on convex, steep, concave and flat ground and on the vertical side
//! walls of a self-made part. Verify judges the part grown by `s`.
//!
//! Provenance: our own generated part (a dome and a round groove on a
//! slab); no vendor material, no user file.
//!
//! Gate map: covers app::operation (generate's Finish3D arm, finish3d_tool,
//! rotary_law, types::sane, params digest), app::project (params),
//! camcraft_motion::finishing3d (leave), camcraft_sim::verify (finish),
//! app::posting.

use flecs_ecs::prelude::World;

use camcraft_app::cl::{Move, MoveKind, Toolpath};
use camcraft_app::commands::{AddTool, CreateOperation, GenerateOperation, History, ImportModel, SetStock};
use camcraft_app::finishing3d::{FinishPattern, GapLink};
use camcraft_app::geometry::{Mesh, Point3, Triangle};
use camcraft_app::operation::{self, Height, OpParams, SrcRef};
use camcraft_app::schema::{Location, Operation};
use camcraft_app::stock::StockShape;
use camcraft_app::stock_sim::dist_seg_tri;
use camcraft_app::tools::{Tool, ToolKind, catalog};
use camcraft_app::verify::{self, Mode, ToolGeom, VerifyContext, Warning};
use camcraft_app::world::new_world;

const HALF: &str = "T1 BALL 1/2";
const QUARTER: &str = "T2 BALL 1/4";
const TOL: f64 = 0.05;
const LEAVE: f64 = 0.3;

/// The part's top: a slab at z 10 with a hemisphere (radius 10, centre
/// (-15, 0)) on it and a round groove (radius 8, axis along Y at x 15)
/// in it.
fn height(x: f64, y: f64) -> f64 {
    let d2 = (x + 15.0).powi(2) + y * y;
    let dome = (100.0 - d2).max(0.0).sqrt();
    let groove = (64.0 - (x - 15.0).powi(2)).max(0.0).sqrt();
    10.0 + dome - groove
}

/// A closed solid: the height field on a 1 mm grid over x -30..30,
/// y -15..15, a flat bottom at z 0 on the same grid, and side walls.
fn part() -> Mesh {
    let (nx, ny, x0, y0) = (60usize, 30usize, -30.0, -15.0);
    let top = |i: usize, j: usize| Point3::new(x0 + i as f64, y0 + j as f64, height(x0 + i as f64, y0 + j as f64));
    let bot = |i: usize, j: usize| Point3::new(x0 + i as f64, y0 + j as f64, 0.0);
    let mut t = Vec::new();
    for i in 0..nx {
        for j in 0..ny {
            let (a, b, c, d) = (top(i, j), top(i + 1, j), top(i + 1, j + 1), top(i, j + 1));
            t.push(Triangle::new(a, b, c));
            t.push(Triangle::new(a, c, d));
            let (a, b, c, d) = (bot(i, j), bot(i + 1, j), bot(i + 1, j + 1), bot(i, j + 1));
            t.push(Triangle::new(a, c, b));
            t.push(Triangle::new(a, d, c));
        }
    }
    let mut wall = |p: [(usize, usize); 2]| {
        let (a, b) = (top(p[0].0, p[0].1), top(p[1].0, p[1].1));
        let (c, d) = (bot(p[1].0, p[1].1), bot(p[0].0, p[0].1));
        t.push(Triangle::new(a, d, c));
        t.push(Triangle::new(a, c, b));
    };
    for i in 0..nx {
        wall([(i + 1, 0), (i, 0)]);
        wall([(i, ny), (i + 1, ny)]);
    }
    for j in 0..ny {
        wall([(0, j), (0, j + 1)]);
        wall([(nx, j + 1), (nx, j)]);
    }
    Mesh::from_facets(t)
}

fn ball(d: f64) -> Tool {
    let base = catalog().into_iter().find(|(n, _)| *n == "BN-1200-2FL").or_else(|| catalog().into_iter().next()).map(|(_, t)| t).expect("catalog tool");
    Tool { kind: ToolKind::BallNose, diameter: d, flutes: Some(2), flute_len: 30.0, shank_d: d, shank_len: 40.0, holder_d: 44.0, holder_len: 35.0, corner_r: 0.0, nose_radius: 0.0, tip_angle: 0.0, rpm: 10000.0, ..base }
}

fn world() -> (World, History) {
    let world = new_world();
    let mut h = History::default();
    h.execute(&world, ImportModel::from_mesh("PART", part()));
    // A box blank 60 x 30 x 22 standing on the part's base.
    h.execute(&world, SetStock::new(&world, StockShape::Box { dx: 60.0, dy: 30.0, dz: 22.0 }, Location::default()).expect("stock"));
    h.execute(&world, AddTool::new(&world, HALF, ball(12.7)).expect("1/2 ball"));
    h.execute(&world, AddTool::new(&world, QUARTER, ball(6.35)).expect("1/4 ball"));
    (world, h)
}

fn finish(pattern: FinishPattern, leave: f64) -> OpParams {
    OpParams::Finish3D {
        pattern,
        direction_angle: 0.0,
        stepover: None,
        tolerance: TOL,
        chord_tolerance: None,
        holder_tilt: None,
        boundary_pass: false,
        boundary_feed: None,
        stock_to_leave: leave,
        clearance_z: Height::fixed(40.0),
        retract_z: Some(Height::fixed(25.0)),
        top_z: Height::fixed(21.0),
        bottom_z: Height::fixed(2.0),
        feed: 1500.0,
        plunge_feed: 500.0,
        climb: true,
        ramp: false,
        min_step: None,
        ramp_angle: 45.0,
        entry_ramp: false,
        steep_stepover: None,
        pencil_reference: None,
        fill_openings: None,
        gap_link: GapLink::Jump,
        waterlines: true,
        stepdown: None,
        pass_start: Default::default(),
        picks: Default::default(),
    }
}

fn op(tool: &str, params: OpParams) -> Operation {
    Operation { tool: tool.into(), src: SrcRef::Entity("PART".into()), params, stamp: None, setup: None, area: Default::default(), coolant: Default::default(), after: Default::default(), suppressed: false }
}

/// The ball centres of every cutting move: tips lifted by `r`.
fn centre_segments(path: &Toolpath, r: f64) -> Vec<(Point3, Point3)> {
    let up = |p: Point3| Point3::new(p.x, p.y, p.z + r);
    path.moves.iter().filter(|m: &&Move| m.kind != MoveKind::Rapid).flat_map(|m| m.segments3(0.002)).map(|(a, b)| (up(a), up(b))).collect()
}

/// The smallest exact distance of the centre segments to the model,
/// less `r`: the thinnest stock the path leaves anywhere. Facets are
/// binned by XY so only those within reach are read.
fn thinnest(segs: &[(Point3, Point3)], facets: &[Triangle], r: f64) -> f64 {
    let reach = r + 1.0;
    let bins = Bins::of(facets.iter().map(|t| (t.a.x.min(t.b.x).min(t.c.x), t.a.x.max(t.b.x).max(t.c.x), t.a.y.min(t.b.y).min(t.c.y), t.a.y.max(t.b.y).max(t.c.y))));
    let mut best = f64::INFINITY;
    for &(a, b) in segs {
        for i in bins.near(a.x.min(b.x) - reach, a.x.max(b.x) + reach, a.y.min(b.y) - reach, a.y.max(b.y) + reach) {
            best = best.min(dist_seg_tri(a, b, &facets[i]) - r);
        }
    }
    best
}

/// Items binned by their XY boxes on a 2 mm grid over x -40..40, y -25..25.
struct Bins(Vec<Vec<usize>>);

impl Bins {
    const CELL: f64 = 2.0;
    const NX: usize = 40;
    const NY: usize = 25;
    fn cell(x: f64, y: f64) -> (usize, usize) {
        let i = ((x + 40.0) / Self::CELL).floor().clamp(0.0, (Self::NX - 1) as f64) as usize;
        let j = ((y + 25.0) / Self::CELL).floor().clamp(0.0, (Self::NY - 1) as f64) as usize;
        (i, j)
    }
    fn of(boxes: impl Iterator<Item = (f64, f64, f64, f64)>) -> Self {
        let mut v = vec![Vec::new(); Self::NX * Self::NY];
        for (k, (x0, x1, y0, y1)) in boxes.enumerate() {
            let ((i0, j0), (i1, j1)) = (Self::cell(x0, y0), Self::cell(x1, y1));
            for i in i0..=i1 {
                for j in j0..=j1 {
                    v[i * Self::NY + j].push(k);
                }
            }
        }
        Bins(v)
    }
    fn near(&self, x0: f64, x1: f64, y0: f64, y1: f64) -> Vec<usize> {
        let ((i0, j0), (i1, j1)) = (Self::cell(x0, y0), Self::cell(x1, y1));
        let mut out: Vec<usize> = (i0..=i1).flat_map(|i| (j0..=j1).flat_map(move |j| self.0[i * Self::NY + j].iter().copied())).collect();
        out.sort_unstable();
        out.dedup();
        out
    }
}

fn dist_point_seg(p: Point3, a: Point3, b: Point3) -> f64 {
    let (ab, ap) = ((b.x - a.x, b.y - a.y, b.z - a.z), (p.x - a.x, p.y - a.y, p.z - a.z));
    let l2 = ab.0 * ab.0 + ab.1 * ab.1 + ab.2 * ab.2;
    let t = if l2 > 0.0 { ((ap.0 * ab.0 + ap.1 * ab.1 + ap.2 * ab.2) / l2).clamp(0.0, 1.0) } else { 0.0 };
    let q = (a.x + t * ab.0 - p.x, a.y + t * ab.1 - p.y, a.z + t * ab.2 - p.z);
    (q.0 * q.0 + q.1 * q.1 + q.2 * q.2).sqrt()
}

/// The ground classes the measure reads, by a top facet's centroid.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ground {
    Convex,
    Steep,
    Concave,
    Flat,
    /// The slab's vertical sides.
    Wall,
}

fn ground_of(x: f64, y: f64) -> Option<Ground> {
    if x.abs() > 29.999 || y.abs() > 14.999 {
        return Some(Ground::Wall);
    }
    if y.abs() > 11.0 {
        return None;
    }
    let d = ((x + 15.0).powi(2) + y * y).sqrt();
    match () {
        _ if d < 6.0 => Some(Ground::Convex),
        _ if (8.0..9.4).contains(&d) => Some(Ground::Steep),
        _ if (x - 15.0).abs() < 5.0 => Some(Ground::Concave),
        // Clear of the dome's foot, where a 1/2 in ball's corner shadow ends.
        _ if (1.0..5.0).contains(&x) => Some(Ground::Flat),
        _ => None,
    }
}

/// Per ground class, the (min, max) stock standing on the model's top
/// facets (sampled at their centroids): the exact distance to the
/// nearest ball centre, less `r`.
fn stock_on(segs: &[(Point3, Point3)], r: f64, ground: Ground) -> (f64, f64) {
    let mesh = part();
    let reach = r + 1.0;
    let bins = Bins::of(segs.iter().map(|(a, b)| (a.x.min(b.x), a.x.max(b.x), a.y.min(b.y), a.y.max(b.y))));
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for t in mesh.facets.iter() {
        let c = Point3::new((t.a.x + t.b.x + t.c.x) / 3.0, (t.a.y + t.b.y + t.c.y) / 3.0, (t.a.z + t.b.z + t.c.z) / 3.0);
        if c.z < 3.0 || ground_of(c.x, c.y) != Some(ground) {
            continue;
        }
        let mut near = f64::INFINITY;
        for i in bins.near(c.x - reach, c.x + reach, c.y - reach, c.y + reach) {
            let (a, b) = segs[i];
            near = near.min(dist_point_seg(c, a, b));
        }
        lo = lo.min(near - r);
        hi = hi.max(near - r);
    }
    (lo, hi)
}

fn generate(world: &World, tool: &str, params: OpParams) -> (Toolpath, Vec<Warning>) {
    match operation::generate(world, &op(tool, params), "Finish") {
        Ok(v) => v,
        Err(e) => panic!("3D Finish must generate: {e}"),
    }
}

/// The 1/4 in ball leaving 0.3: never thinner than `s - tol` anywhere,
/// and on convex, steep and concave ground never thicker than
/// `s + tol + scallop`; verify reads neither the allowance as rest nor
/// as a gouge.
#[test]
fn a_ball_leaves_its_allowance_on_convex_steep_and_concave_ground() {
    let (world, _h) = world();
    let r = 6.35 * 0.5;
    let (path, warns) = generate(&world, QUARTER, finish(FinishPattern::Parallel, LEAVE));
    assert!(!warns.iter().any(Warning::blocks_post), "verify must judge the allowance, not convict it: {warns:?}");
    assert!(path.notes.iter().any(|n| n.contains("0.300 mm stock to leave")), "{:?}", path.notes);
    let segs = centre_segments(&path, r);
    let thin = thinnest(&segs, &part().facets, r);
    assert!(thin >= LEAVE - TOL, "the path cuts into its allowance: thinnest stock {thin}");
    // The same op leaving nothing: its own cusps are the scallop term.
    let zero = centre_segments(&generate(&world, QUARTER, finish(FinishPattern::Parallel, 0.0)).0, r);
    for g in [Ground::Convex, Ground::Steep, Ground::Concave, Ground::Flat, Ground::Wall] {
        let (lo, hi) = stock_on(&segs, r, g);
        let (lo0, hi0) = stock_on(&zero, r, g);
        eprintln!("{g:?}: stock {lo:.4} .. {hi:.4}; leaving nothing {lo0:.4} .. {hi0:.4}");
        assert!(lo >= LEAVE - TOL, "{g:?}: {lo}");
        // Never thicker than the allowance plus the tolerance plus the
        // pass's own scallop (what the same op leaves cutting to the model).
        assert!(hi <= LEAVE + TOL + hi0.max(TOL) + 0.02, "{g:?}: {hi} (leaving nothing: {hi0})");
    }
}

/// The mutation a reviewer fears: the tip raised by `s` and the radius
/// left alone. On the steep flank the stock is only `s cos(slope)`; the
/// measure above fails it, and verify convicts it against the allowance.
#[test]
fn raising_the_tip_alone_fails_on_the_steep_flank_and_verify_convicts_it() {
    let (world, _h) = world();
    let r = 6.35 * 0.5;
    let (mut path, _) = generate(&world, QUARTER, finish(FinishPattern::Parallel, 0.0));
    for m in &mut path.moves {
        m.from.z += LEAVE;
        m.to.z += LEAVE;
    }
    let segs = centre_segments(&path, r);
    let (lo, _) = stock_on(&segs, r, Ground::Steep);
    assert!(lo < LEAVE - TOL, "a tip-only lift must read thin on the steep flank: {lo}");
    let mesh = part();
    let geom = ToolGeom { radius: r, nose_radius: 0.0, flute_len: 30.0, shank_radius: r, shank_len: 40.0, holder_radius: 22.0, holder_len: 35.0 };
    let cx = |leave: f64| VerifyContext { model: Some(&mesh.facets[..]), tool: &geom, mode: Mode::Envelope, finish_tol: Some(TOL), stock_to_leave: leave, ball_leave: leave, ..Default::default() };
    let gouge = |w: &[Warning]| w.iter().find_map(|w| match w {
        Warning::Envelope { gouge_mm, .. } => Some(*gouge_mm),
        _ => None,
    });
    let mutated = verify::verify(&path, &cx(LEAVE));
    assert!(gouge(&mutated).is_some_and(|g| g > TOL), "verify must convict the tip-only lift against the allowance: {mutated:?}");
    let (good, _) = generate(&world, QUARTER, finish(FinishPattern::Parallel, LEAVE));
    let honest = verify::verify(&good, &cx(LEAVE));
    assert!(gouge(&honest).is_none(), "{honest:?}");
}

/// Every ball pattern honours the allowance (one planning frame for all)
/// or refuses on this part for its own reason, never for the allowance;
/// a flat end mill refuses a non-zero allowance by name.
#[test]
fn every_ball_pattern_honours_the_allowance_and_a_flat_mill_refuses_it() {
    use FinishPattern::*;
    let (world, mut h) = world();
    let r = 6.35 * 0.5;
    let mesh = part();
    for p in [Waterline, Parallel, ParallelMulti, Scallop, Radial, Spiral, Contour, Project, SteepShallow, Flat, Pencil, Corner, Ramp, MorphSpiral, Geodesic, Blend, Morph, Flow] {
        match operation::generate(&world, &op(QUARTER, finish(p, LEAVE)), "Finish") {
            Ok((path, warns)) => {
                let thin = thinnest(&centre_segments(&path, r), &mesh.facets, r);
                eprintln!("{p:?}: thinnest {thin:.4}, blocking {}", warns.iter().filter(|w| w.blocks_post()).count());
                assert!(path.moves.is_empty() || thin >= LEAVE - TOL, "{p:?} cuts into the allowance: {thin}");
                assert!(!warns.iter().any(|w| matches!(w, Warning::Envelope { gouge_mm, .. } if *gouge_mm > TOL)), "{p:?}: {warns:?}");
            }
            Err(e) => {
                eprintln!("{p:?}: refused: {e}");
                assert!(!e.to_string().contains("must be 0 or more"), "{p:?}: {e}");
            }
        }
    }
    let flat = Tool { kind: ToolKind::EndMill, corner_r: 0.0, ..ball(6.0) };
    h.execute(&world, AddTool::new(&world, "T3 FLAT", flat).expect("flat"));
    let mut params = finish(Waterline, LEAVE);
    if let OpParams::Finish3D { stepdown, .. } = &mut params {
        *stepdown = Some(1.0);
    }
    match operation::generate(&world, &op("T3 FLAT", params), "Flat finish") {
        Ok(_) => panic!("a flat end mill must refuse a stock to leave"),
        Err(e) => assert!(e.to_string().contains("leaves stock with a ball-nose only"), "{e}"),
    }
}

/// The allowance is a document field: absent from the file at 0 (old
/// projects read unchanged), kept at 0.3, refused negative, and a
/// changed allowance makes the stamp move.
#[test]
fn the_allowance_is_saved_stamped_and_refused_negative() {
    let (world, mut h) = world();
    let src = SrcRef::Entity("PART".into());
    let stamp = |leave: f64| operation::current_stamp(&world, QUARTER, &src, &finish(FinishPattern::Parallel, leave), "S", None);
    assert_ne!(stamp(0.0), stamp(LEAVE));
    assert_ne!(stamp(0.2), stamp(LEAVE));
    assert!(finish(FinishPattern::Parallel, -0.1).stored_refusal().is_some_and(|m| m.contains("must be 0 or more")));
    h.execute(&world, CreateOperation::new(&world, "Zero", QUARTER, src.clone(), finish(FinishPattern::Parallel, 0.0)).expect("op"));
    h.execute(&world, CreateOperation::new(&world, "Semi", QUARTER, src, finish(FinishPattern::Parallel, LEAVE)).expect("op"));
    let file = std::env::temp_dir().join(format!("camcraft-finish-leave-{}.camproj", std::process::id()));
    camcraft_app::project::save(&world, &file).expect("save");
    let text = std::fs::read_to_string(&file).expect("read");
    assert_eq!(text.matches("stock_to_leave").count(), 1, "only the non-zero allowance is written");
    let back = new_world();
    camcraft_app::project::load(&back, &file).expect("load");
    let _ = std::fs::remove_file(&file);
    let semi = camcraft_app::model::find_by_name(&back, "Semi").and_then(|e| camcraft_app::model::operation_of(&back, &e)).expect("op");
    assert!(matches!(semi.params, OpParams::Finish3D { stock_to_leave, .. } if stock_to_leave == LEAVE));
}

/// The semi-finish (1/2 in ball, 0.3) and the finish (1/4 in ball, 0)
/// as one program: both verify clean and the program posts; the stock
/// after the first is about 0.3 on open ground, and the second takes it.
#[test]
fn a_semi_finish_then_finish_program_verifies_and_posts() {
    let (world, mut h) = world();
    let src = SrcRef::Entity("PART".into());
    h.execute(&world, CreateOperation::new(&world, "Semi", HALF, src.clone(), finish(FinishPattern::Parallel, LEAVE)).expect("semi"));
    h.execute(&world, CreateOperation::new(&world, "Final", QUARTER, src, finish(FinishPattern::Parallel, 0.0)).expect("final"));
    for name in ["Semi", "Final"] {
        h.execute(&world, GenerateOperation::new(&world, name).expect("generate"));
        let e = camcraft_app::model::find_by_name(&world, name).expect("op");
        let tp = camcraft_app::model::toolpath_of(&world, &e).expect("toolpath");
        assert!(!tp.warnings.iter().any(Warning::blocks_post), "{name}: {:?}", tp.warnings);
    }
    let semi = generate(&world, HALF, finish(FinishPattern::Parallel, LEAVE)).0;
    let fin = generate(&world, QUARTER, finish(FinishPattern::Parallel, 0.0)).0;
    let (s1, s2) = (centre_segments(&semi, 6.35), centre_segments(&fin, 3.175));
    for g in [Ground::Convex, Ground::Flat] {
        let (lo1, hi1) = stock_on(&s1, 6.35, g);
        let (lo2, hi2) = stock_on(&s2, 3.175, g);
        eprintln!("{g:?}: after the semi {lo1:.4}..{hi1:.4}, after the finish {lo2:.4}..{hi2:.4}");
        assert!(lo1 >= LEAVE - TOL && hi1 <= LEAVE + 2.0 * TOL + 0.02, "{g:?} semi: {lo1}..{hi1}");
        assert!(lo2 >= -TOL && hi2 <= 2.0 * TOL + 0.02, "{g:?} finish: {lo2}..{hi2}");
    }
    match camcraft_app::posting::post_setup_unwritten(&world) {
        Ok(p) => assert!(p.program.contains("G1") || p.program.contains("G01"), "the program posts moves"),
        Err(e) => panic!("the two-op program must post: {e}"),
    }
}
