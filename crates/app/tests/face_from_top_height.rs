//! #5890: a Face operation is set up from a height, with no face pick:
//! the seeded Face stands on the stock top, and "model top" is a height
//! reference, so a filleted part whose flat top cannot be told apart by
//! a click is still faced to its top. Provenance: own test of the
//! shipped height references; no outside source.
//!
//! Gate map (#5890): covers app::operation::heights, app::operation::generate.

mod area_support;

use area_support::*;
use camcraft_app::commands::GenerateOperation;
use camcraft_app::geometry::{Mesh, Point3, Triangle};
use camcraft_app::operation::HeightReference;

const MILL: &str = "EM-0400-2FL";
const TOP: f64 = 10.0;

/// A 40 x 40 x 10 plate whose long top edges are rounded (r 3, 6 chords).
fn plate() -> Mesh {
    let (w, h, d, r, seg) = (40.0_f64, TOP, 40.0_f64, 3.0_f64, 6usize);
    let step = std::f64::consts::FRAC_PI_2 / seg as f64;
    let mut p = vec![[0.0, 0.0], [w, 0.0]];
    for k in 0..=seg {
        let a = k as f64 * step;
        p.push([w - r + r * a.cos(), h - r + r * a.sin()]);
    }
    for k in (0..=seg).rev() {
        let a = k as f64 * step;
        p.push([r - r * a.cos(), h - r + r * a.sin()]);
    }
    let n = p.len();
    let v = |i: usize, y: f64| Point3::new(p[i % n][0], y, p[i % n][1]);
    let mut t = Vec::new();
    for i in 0..n {
        t.push(Triangle::new(v(i, 0.0), v(i, d), v(i + 1, d)));
        t.push(Triangle::new(v(i, 0.0), v(i + 1, d), v(i + 1, 0.0)));
    }
    for k in 1..n - 1 {
        t.push(Triangle::new(v(0, 0.0), v(k, 0.0), v(k + 1, 0.0)));
        t.push(Triangle::new(v(0, d), v(k + 1, d), v(k, d)));
    }
    Mesh::from_facets(t)
}

#[test]
fn a_face_stands_on_the_model_top_with_no_face_pick() {
    let world = new_world();
    let mut h = History::default();
    let tool = catalog().into_iter().find(|(n, _)| *n == MILL).map(|(_, t)| t).expect("tool");
    h.execute(&world, AddTool::new(&world, MILL, tool).expect("tool"));
    h.execute(&world, ImportModel::from_mesh("part", plate()));
    let at = Location { pos: Point3::new(20.0, 20.0, 0.0), ..Default::default() };
    h.execute(&world, SetStock::new(&world, StockShape::Box { dx: 44.0, dy: 44.0, dz: 14.0 }, at).expect("stock"));
    let mut p = face(0.0);
    if let OpParams::Face { cut_z, clearance_z, .. } = &mut p {
        *cut_z = Height::of(HeightReference::TopOfModel, 0.0);
        *clearance_z = Height::fixed(20.0);
    }
    h.execute(&world, CreateOperation::new(&world, "F1", MILL, SrcRef::Stock, p).expect("create"));
    h.execute(&world, GenerateOperation::new(&world, "F1").expect("generate"));
    let e = model::find_by_name(&world, "F1").expect("op");
    let tp = model::toolpath_of(&world, &e).expect("cached path");
    let cuts: Vec<_> = tp.path.moves.iter().filter(|m| m.kind == MoveKind::Feed).collect();
    assert!(!cuts.is_empty(), "the Face cuts");
    assert!(cuts.iter().all(|m| (m.from.z - TOP).abs() < 1e-9), "every row at the model top {TOP}");
}
