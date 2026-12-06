//! #5680: the 3D Pocket's verify block runs the skin law. A lift the
//! generator cannot feed (here: a retract feed that is not a number,
//! which only a job built past the command checks can carry) stays a
//! rapid, and the verdict must convict it as `rapid_in_stock` - so a
//! verdict that lost the skin law's call goes red here, with the
//! generator's rewrite still on.

use crate::cl::MoveKind;
use crate::commands::{AddTool, CreateOperation, GenerateOperation, History, ImportModel, SetStock};
use crate::geometry::{cube, Mesh, Point3, Triangle};
use crate::machining2d::{AdaptiveMethod, PassStart, PocketStrategy};
use crate::machining3d::Entry3D;
use crate::operation::{Height, OpParams, SrcRef};
use crate::schema::Location;
use crate::stock::StockShape;
use crate::tools::{catalog, ToolKind};
use crate::verify::Warning;

const TOOL: &str = "FACE D50 R4";

/// The issue's part: a 160 x 160 x 15 base with a 60 x 40 tower to Z75.
fn part() -> Mesh {
    let mut facets = Vec::new();
    let base = cube(Point3::new(-80.0, -80.0, 0.0), Point3::new(80.0, 80.0, 15.0));
    facets.extend(base.facets[0..2].iter().cloned());
    facets.extend(base.facets[4..12].iter().cloned());
    let tower = cube(Point3::new(-30.0, -20.0, 15.0), Point3::new(30.0, 20.0, 75.0));
    facets.extend(tower.facets[2..12].iter().cloned());
    let o = [(-80.0, -80.0), (80.0, -80.0), (80.0, 80.0), (-80.0, 80.0)].map(|(x, y)| Point3::new(x, y, 15.0));
    let i = [(-30.0, -20.0), (30.0, -20.0), (30.0, 20.0), (-30.0, 20.0)].map(|(x, y)| Point3::new(x, y, 15.0));
    for k in 0..4 {
        let (a, b, c, d) = (o[k], o[(k + 1) % 4], i[(k + 1) % 4], i[k]);
        facets.push(Triangle::new(a, b, c));
        facets.push(Triangle::new(a, c, d));
    }
    Mesh::from_facets(facets)
}

fn pocket(top: f64, bottom: f64, stepdown: f64, leave: f64, entry: Entry3D) -> OpParams {
    OpParams::Pocket3D {
        pass_start: PassStart::Outside,
        links: crate::links::Links::ROUGH3D,
        stepover: 34.0,
        stock_to_leave: leave,
        clearance_z: Height::fixed(100.0),
        retract_z: None,
        top_z: Height::fixed(top),
        bottom_z: Height::fixed(bottom),
        stepdown,
        feed: 3600.0,
        plunge_feed: 1200.0,
        climb: true,
        strategy: PocketStrategy::OffsetRings,
        entry,
        helix_radius: 10.0,
        rest_rough: false,
        optimal_load: crate::load::DEFAULT_OPTIMAL_LOAD,
        feed_opt: false,
        shell: false,
        method: AdaptiveMethod::Spiral,
        picks: Default::default(),
    }
}

#[test]
fn the_verify_block_convicts_a_lift_through_the_skin_the_generator_left() {
    let world = crate::world::new_world();
    let mut h = History::default();
    let mut tool = catalog().into_iter().find(|(n, _)| *n == "EM-1000-4FL").map(|(_, t)| t).expect("catalog entry");
    tool.kind = ToolKind::BullNose;
    tool.diameter = 50.0;
    tool.corner_r = 4.0;
    tool.flute_len = 14.0;
    tool.shank_d = 40.0;
    tool.shank_len = 60.0;
    tool.holder_d = 63.0;
    tool.holder_len = 70.0;
    tool.flutes = Some(4);
    tool.center_cutting = false;
    h.execute(&world, AddTool::new(&world, TOOL, tool).expect("the face mill"));
    let stock = SetStock::new(&world, StockShape::Box { dx: 170.0, dy: 170.0, dz: 80.0 }, Location::default());
    h.execute(&world, stock.expect("box stock"));
    h.execute(&world, ImportModel::from_mesh("PART", part()));
    for (name, params) in [
        ("rough", pocket(80.0, 15.3, 6.0, 0.3, Entry3D::Helix)),
        ("floor", pocket(15.6, 15.001, 0.6, 0.0, Entry3D::Plunge)),
    ] {
        let cmd = CreateOperation::new(&world, name, TOOL, SrcRef::Entity("PART".into()), params);
        h.execute(&world, cmd.expect("create"));
        h.execute(&world, GenerateOperation::new(&world, name).expect("generate"));
    }
    let e = crate::model::find_by_name(&world, "floor").expect("the floor op");
    let op = crate::model::operation_of(&world, &e).expect("its operation");
    let mut job = super::job::collect_job(&world, &op, "floor").expect("the floor job");
    if let OpParams::Pocket3D { links, .. } = &mut job.params {
        links.approach.retract_feed = Some(f64::NAN);
    }
    let (path, warns) = super::generate::run_job(job).expect("the floor generates");
    let lifts: Vec<usize> = warns
        .iter()
        .filter_map(|w| match w {
            Warning::RapidInStock { at } => Some(*at),
            _ => None,
        })
        .collect();
    assert!(!lifts.is_empty(), "the lifts through the skin are convicted: {warns:?}");
    for at in lifts {
        let m = path.moves.get(at).expect("a convicted move");
        assert!(m.kind == MoveKind::Rapid && m.from.x == m.to.x && m.from.y == m.to.y && m.to.z > m.from.z, "{at}: {m:?}");
    }
}
