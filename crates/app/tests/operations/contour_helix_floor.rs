//! #9163: the hole of a plate as an Inside 2D Contour, Helix entry, more
//! levels than one. The turns of each level are a whole number, so the first
//! helix could drop more in one turn than the second one, and the second cut
//! more than one stepdown: under a box stock that stands over Top Z, and with
//! no such stock where the transition has its own pitch. Both jobs posted with
//! no warning.
//!
//! Gate map (#9163): covers app::operation (generate),
//! motion::machining2d (contour_bore_helix).
//!
//! Provenance: the inputs of issue #9163, our own plate
//! (`common::solid_part`) and our own height map; no vendor material.

use super::common::solid_part::{cap, rect, walls};

use camcraft_app::cl::{MoveKind, Toolpath};
use camcraft_app::commands::{AddTool, CreateOperation, GenerateOperation, History, ImportModel, SetStock};
use camcraft_app::geometry::{Mesh, feature};
use camcraft_app::links::{Link, Links};
use camcraft_app::machining2d::{Lead, Side};
use camcraft_app::machining3d::Entry3D;
use camcraft_app::operation::{FeatureSel, GeoSel, Height, OpParams, SrcRef};
use camcraft_app::schema::Location;
use camcraft_app::stock::StockShape;
use camcraft_app::tools::catalog;
use camcraft_app::world::new_world;
use camcraft_app::{model, posting};

const TOOL: &str = "EM-0600-4FL";
const R: f64 = 3.0;
const TOP: f64 = 20.0;
/// Half the side of the plate and its stock, and of the hole.
const HALF: f64 = 35.0;
const HOLE: f64 = 20.0;

struct Job {
    transition: Option<Entry3D>,
    pitch: f64,
    radius: f64,
    stepdown: f64,
}

/// The path of `job` two stepdowns deep with stock `carried` mm over Top Z (the
/// shank of the tool meets the stock one level deeper). The job posts, and its
/// verdict has no warning.
fn path(job: &Job, carried: f64) -> Toolpath {
    let world = new_world();
    let mut h = History::default();
    let (o, i) = (rect(-HALF, -HALF, HALF, HALF), rect(-HOLE, -HOLE, HOLE, HOLE));
    let mut f = Vec::new();
    walls(&o, 0.0, TOP, true, &mut f);
    walls(&i, 0.0, TOP, false, &mut f);
    cap(&o, Some(&i), 0.0, false, &mut f);
    cap(&o, Some(&i), TOP, true, &mut f);
    h.execute(&world, ImportModel::from_mesh("part", Mesh::from_facets(f)));
    let shape = StockShape::Box { dx: 2.0 * HALF, dy: 2.0 * HALF, dz: TOP + carried };
    h.execute(&world, SetStock::new(&world, shape, Location::default()).expect("stock"));
    let tool = catalog().into_iter().find(|(n, _)| *n == TOOL).map(|(_, t)| t).expect("catalog tool");
    h.execute(&world, AddTool::new(&world, TOOL, tool).expect("tool"));
    let part = model::find_by_name(&world, "part").expect("part");
    let features = model::features_of(&world, &part).expect("features");
    let on_rim = |q: &[f64; 3]| (q[2] - TOP).abs() < 1e-6 && q[0].abs().max(q[1].abs()) < HOLE + 1e-6;
    let rim: Vec<GeoSel> = feature::chains(&features)
        .into_iter()
        .filter(|c| {
            let pts = feature::chain_points(&features, c);
            !pts.is_empty() && pts.iter().all(on_rim)
        })
        .map(|c| GeoSel { entity: "part".into(), feature: FeatureSel::Chain(c.id) })
        .collect();
    assert!(!rim.is_empty(), "the edges of the hole");
    let src = SrcRef::Selection(rim);
    let mut links = Links { transition: job.transition, level: Link::Clearance, ..Links::PLANAR };
    links.helix_pitch = job.pitch;
    links.approach.plunge_height = 5.0;
    links.approach.helix_min_radius = 0.0;
    let op = OpParams::Contour {
        stock_to_leave: 0.0,
        clearance_z: Height::fixed(35.0),
        retract_z: Height::fixed(26.0),
        top_z: Height::fixed(TOP),
        bottom_z: Height::fixed(TOP - 2.0 * job.stepdown),
        stepdown: job.stepdown,
        feed: 800.0,
        plunge_feed: 200.0,
        climb: true,
        side: Side::Inside,
        lead: Lead::Linear { length: 3.0 },
        tolerance: 0.01,
        tab_count: 0,
        tab_width: 5.0,
        tab_height: 1.0,
        entry: Entry3D::Helix,
        helix_radius: job.radius,
        blend_turns: false,
        blend_radius: None,
        tilt: None,
        links,
        chain_overrides: Vec::new(),
        finish: None,
        finish_feed: None,
        picks: Default::default(),
        floor_stock: 0.0,
    };
    h.execute(&world, CreateOperation::new(&world, "C1", TOOL, src, op).expect("create"));
    h.execute(&world, GenerateOperation::new(&world, "C1").expect("generate"));
    posting::post_setup_unwritten(&world).expect("the job posts");
    let e = model::find_by_name(&world, "C1").expect("op");
    model::toolpath_of(&world, &e).expect("cached path").path.clone()
}

/// The deepest bite of a feed and of a rapid in the plain box stock, 0.05 mm
/// inside the tool radius on a 0.25 mm grid.
fn bites(t: &Toolpath, stock: f64) -> [f64; 2] {
    let (cell, r) = (0.25, R - 0.05);
    let n = (2.0 * HALF / cell) as usize;
    let mut top = vec![stock; n * n];
    let mut worst = [0.0_f64; 2];
    let span = |c: f64| (((c - r + HALF) / cell).floor().max(0.0) as usize)..(((c + r + HALF) / cell).ceil().max(0.0) as usize).min(n);
    for m in &t.moves {
        let slot = usize::from(m.kind == MoveKind::Rapid);
        for (a, b) in m.segments3(0.001) {
            let len = (b.x - a.x).hypot(b.y - a.y).hypot(b.z - a.z);
            let steps = (len / (cell * 0.5)).ceil().max(1.0) as usize;
            for s in 0..=steps {
                let u = s as f64 / steps as f64;
                let (px, py, pz) = (a.x + u * (b.x - a.x), a.y + u * (b.y - a.y), a.z + u * (b.z - a.z));
                if pz >= stock {
                    continue;
                }
                for j in span(py) {
                    for i in span(px) {
                        let (cx, cy) = ((i as f64 + 0.5) * cell - HALF, (j as f64 + 0.5) * cell - HALF);
                        let h = &mut top[j * n + i];
                        if (cx - px).powi(2) + (cy - py).powi(2) <= r * r && pz < *h {
                            worst[slot] = worst[slot].max(*h - pz);
                            *h = pz;
                        }
                    }
                }
            }
        }
    }
    worst
}

fn assert_one_stepdown(job: &Job, carried: f64) {
    let t = path(job, carried);
    let [feed, rapid] = bites(&t, TOP + carried);
    let label = format!("radius {}, stepdown {}, pitch {}, stock +{carried}", job.radius, job.stepdown, job.pitch);
    assert!(feed > 1.0, "{label}: the path cuts the stock");
    assert!(feed <= job.stepdown + 1e-3, "{label}: {feed:.3} mm deep; notes {:?}", t.notes);
    assert!(rapid <= 1e-3, "{label}: a rapid {rapid:.3} mm in stock; notes {:?}", t.notes);
}

/// Radius 4 is the deep one: 4.437 mm with 2 mm of stock and 4.468 mm with 3 mm
/// before the fix. The application states the top of that stock here.
#[test]
fn the_second_helix_cuts_one_stepdown_under_stock_over_top_z() {
    for radius in [3.0, 4.0] {
        for carried in [1.0, 2.0, 3.0, 3.5, 4.0] {
            assert_one_stepdown(&Job { transition: None, pitch: 0.0, radius, stepdown: 4.0 }, carried);
        }
    }
}

#[test]
fn the_second_helix_with_its_own_pitch_cuts_one_stepdown() {
    assert_one_stepdown(&Job { transition: Some(Entry3D::Helix), pitch: 4.0, radius: 3.5, stepdown: 2.0 }, 0.0);
}
