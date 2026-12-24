//! #4885: Face under both planners. One job of a box stock, generated on v1
//! and on v2, each path read by the independent measure of
//! `motion/tests/kernel_laws/face_measure.rs` (built from the emitted moves
//! and the stock only). The four jobs of the plan: the recorded 80 x 50
//! job, the thin 48.1 wide job, the default Face of the window and the
//! 50 mm face mill. The matrix and the refusals are in
//! `planner_compare_face_cases.rs`.
//! Provenance: our own tests, specced from the plan of the issue.

use camcraft_app::cl::Toolpath;
use camcraft_app::commands::{AddTool, CreateIndexableMill, CreateOperation, GenerateOperation, History, ImportModel, SetStock};
use camcraft_app::component_library::builtins;
use camcraft_app::geometry::{Point3, cube};
use camcraft_app::model;
use camcraft_app::operation::planner_choice::{planner_env_override, set_planner_choice};
use camcraft_app::operation::{self, Height, OpParams, OpType, SrcRef};
use camcraft_app::schema::Location;
use camcraft_app::stock::StockShape;
use camcraft_app::tools::catalog;
use camcraft_app::world::new_world;
use flecs_ecs::prelude::World;

use super::planner_compare::{OP, Planned, cached};

#[path = "../../../motion/tests/kernel_laws/face_measure.rs"]
pub(super) mod measure;

pub(super) const FACE_MILL: [&str; 2] = ["builtin:body:face-mill-50-se1204", "builtin:insert:SEHT120408"];

/// The cutter of a job: a catalog end mill, or the built-in 45 degree face mill.
#[derive(Clone, Copy, Debug)]
pub(super) enum Cutter {
    Mill(&'static str),
    FaceMill,
}

/// One Face job: the box stock (about the origin in X and Y, Z from 0 to `dz`), the cutter, an optional
/// part under the face, and the edit of the seeded Face.
#[derive(Clone, Copy)]
pub(super) struct Fix {
    pub dx: f64,
    pub dy: f64,
    pub dz: f64,
    pub cutter: Cutter,
    pub part_top: Option<f64>,
    pub edit: fn(&mut OpParams),
}

impl Fix {
    /// The measure's view of the job: the stock, its top, the face, and the cutter's flat and full radius.
    pub(super) fn measure_job(&self, floor: f64) -> measure::Job {
        let (flat, full) = match self.cutter {
            Cutter::Mill(name) => {
                let d = catalog().into_iter().find(|(n, _)| *n == name).map(|(_, t)| t.diameter).unwrap_or(0.0);
                (d, d)
            }
            Cutter::FaceMill => (48.4, 60.0),
        };
        measure::Job {
            stock: [-self.dx / 2.0, -self.dy / 2.0, self.dx / 2.0, self.dy / 2.0],
            top: self.dz,
            floor,
            flat_r: flat / 2.0,
            cut_r: full / 2.0,
            flute: 20.0,
            holder_r: 25.0,
            holder_len: 40.0,
            ..measure::Job::default()
        }
    }
}

/// The seeded Face on the tool, then the job's edit.
pub(super) fn params(world: &World, tool: &str, edit: fn(&mut OpParams)) -> OpParams {
    let mut p = operation::seed_params(OpType::Face.ordinal());
    let e = model::find_by_name(world, tool).expect("tool entity");
    operation::seed_for_tool(world, &mut p, &model::tool_of(world, &e).expect("tool"));
    edit(&mut p);
    p
}

pub(super) fn world_of(f: &Fix) -> (World, History) {
    let world = new_world();
    let mut h = History::default();
    h.execute(&world, SetStock::new(&world, StockShape::Box { dx: f.dx, dy: f.dy, dz: f.dz }, Location::default()).expect("stock"));
    if let Some(top) = f.part_top {
        let half = (f.dx.min(f.dy) / 2.0 - 5.0).max(1.0);
        h.execute(&world, ImportModel::from_mesh("part", cube(Point3::new(-half, -half, 0.0), Point3::new(half, half, top))));
    }
    let tool = match f.cutter {
        Cutter::Mill(name) => {
            let (_, t) = catalog().into_iter().find(|(n, _)| *n == name).expect("catalog");
            h.execute(&world, AddTool::new(&world, name, t).expect("tool"));
            name
        }
        Cutter::FaceMill => {
            let part = |id: &str| builtins().into_iter().find(|c| c.component.id() == id).expect("built-in component");
            h.execute(&world, CreateIndexableMill::new(&world, "T", &part(FACE_MILL[0]), Some(&part(FACE_MILL[1])), 4, &[]).expect("mill"));
            "T"
        }
    };
    let p = params(&world, tool, f.edit);
    h.execute(&world, CreateOperation::new(&world, OP, tool, SrcRef::Stock, p).expect("create the Face"));
    (world, h)
}

/// The Face of `f` generated under one Settings choice: its path, or the refusal text.
pub(super) fn under(f: &Fix, v2: bool) -> Planned {
    assert_eq!(planner_env_override(), None, "CAMCRAFT_PLANNER is set: unset it to run this pin");
    let (world, mut h) = world_of(f);
    set_planner_choice(&world, v2);
    match GenerateOperation::new(&world, OP) {
        Ok(cmd) => {
            h.execute(&world, cmd);
            Planned::Path(Box::new(cached(&world).expect("a generated op has its path")))
        }
        Err(e) => {
            assert!(cached(&world).is_none(), "a refusal leaves no toolpath");
            Planned::Refused(e.to_string())
        }
    }
}

pub(super) fn path_of(p: Planned, what: &str) -> Toolpath {
    match p {
        Planned::Path(t) => *t,
        Planned::Refused(why) => panic!("{what}: refused: {why}"),
    }
}

fn edit_recorded(p: &mut OpParams) {
    if let OpParams::Face { stepover, cut_z, clearance_z, feed, plunge_feed, stepdown, top_z, .. } = p {
        (*stepover, *cut_z, *clearance_z, *feed, *plunge_feed) = (4.0, Height::fixed(9.0), Height::fixed(20.0), 1000.0, 300.0);
        (*stepdown, *top_z) = (None, None);
    }
}

fn edit_default(_: &mut OpParams) {}

fn edit_mill(p: &mut OpParams) {
    if let OpParams::Face { stepover, cut_z, clearance_z, top_z, stepdown, .. } = p {
        (*stepover, *cut_z, *clearance_z, *top_z, *stepdown) = (40.0, Height::fixed(16.0), Height::fixed(30.0), Some(Height::fixed(20.0)), Some(4.0));
    }
}

/// The four jobs of the plan, with the Cut Z of each.
pub(super) fn jobs() -> [(&'static str, Fix, f64); 4] {
    let mill = Cutter::Mill("EM-0800-4FL");
    let base = Fix { dx: 80.0, dy: 50.0, dz: 10.0, cutter: mill, part_top: None, edit: edit_recorded };
    [
        ("recorded 80 x 50, 8 mm, step 4", base, 9.0),
        ("thin 80 x 48.1, 8 mm, step 4", Fix { dy: 48.1, ..base }, 9.0),
        ("window default 40 x 40, 6 mm, part top 20, stock 22", Fix { dx: 40.0, dy: 40.0, dz: 22.0, cutter: Cutter::Mill("EM-0600-4FL"), part_top: Some(20.0), edit: edit_default }, 20.0),
        ("face mill 200 x 160, 50 mm 45 deg, step 40, one level of 4", Fix { dx: 200.0, dy: 160.0, dz: 20.0, cutter: Cutter::FaceMill, part_top: None, edit: edit_mill }, 16.0),
    ]
}

/// Step 1 and 2 of the plan: each job on both planners, read by the measure. The numbers go to the log.
#[test]
fn the_four_jobs_on_both_planners_read_by_the_independent_measure() {
    for (name, fix, floor) in jobs() {
        let mut job = fix.measure_job(floor);
        if matches!(fix.cutter, Cutter::Mill("EM-0600-4FL")) {
            job.step = Some(operation::FACING_STEPDOWN);
        }
        let old = path_of(under(&fix, false), &format!("{name}: v1"));
        let r1 = measure::measure(&old.moves, &job);
        eprintln!("BASELINE v1 | {name} | {}", r1.line(&job));
        assert!(r1.left_area.iter().all(|a| *a < 0.01) && r1.min_tip >= floor - 1e-6 && r1.rapid_in_stock == 0, "{name}: v1 {}", r1.line(&job));
        let new = path_of(under(&fix, true), &format!("{name}: v2"));
        let r2 = measure::measure(&new.moves, &job);
        eprintln!("V2 | {name} | {}", r2.line(&job));
    }
}
