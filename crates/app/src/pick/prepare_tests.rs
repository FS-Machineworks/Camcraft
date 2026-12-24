//! Gate map: app::pick::ray_index and app::pick::ray_index::prepare.
//! The matrix: one body of many solids against the same solids as bodies of
//! their own, which are too small for the index of the snaps, and against
//! the plain ray test over all placed facets.
//! Provenance: CamCraft's own pick rules; no outside material.

use std::sync::Arc;

use super::super::{ARCS, EDGES, MESHES, POINTS, facets, features};
use super::{JOBS, Pending, Prepared, prepare_picks};
use crate::schema::Location;
use crate::geometry::{
    Mesh, Point3, Triangle, cube, cylinder, quat_from_axis_angle, quat_from_euler, transform_point,
};
use crate::pick::{PickBody, PickKinds, PickQuery, PickRay, Projection, feature_graph_in, graph_cache, pick_bodies, soup_hit};

const CELLS: u32 = 40;
const PITCH: f64 = 40.0;

/// A block and a round post in each cell of a row.
fn solids() -> Vec<Vec<Triangle>> {
    let mut out = Vec::new();
    for i in 0..CELLS {
        let x = PITCH * f64::from(i);
        out.push(cube(Point3::new(x, 0.0, 0.0), Point3::new(x + 12.0, 20.0, 10.0)).facets.to_vec());
        let to = |p: Point3| Point3::new(p.x + x + 25.0, p.y + 10.0, p.z);
        out.push(cylinder(12.0, 8.0, 24).facets.iter().map(|t| Triangle::new(to(t.a), to(t.b), to(t.c))).collect());
    }
    out
}

fn body(tris: Vec<Triangle>, pose: Location) -> PickBody {
    PickBody::new("part", Mesh::from_facets(tris).facets, pose)
}

/// Repeatable offsets in -1..1.
fn noise(seed: &mut u64) -> f64 {
    *seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
    f64::from((*seed >> 33) as u32) / f64::from(u32::MAX >> 1) * 2.0 - 1.0
}

#[test]
fn one_large_body_picks_what_its_solids_pick_alone() {
    let pieces = solids();
    let all: Vec<Triangle> = pieces.concat();
    let turn = |axis, deg: f64| quat_from_axis_angle(axis, deg.to_radians());
    let zero = Point3::ZERO;
    let poses = [
        (zero, turn(2, 0.0)),
        (Point3::new(300.0, -40.0, 12.0), turn(2, 30.0)),
        (Point3::new(-5.0, 7.0, 90.0), turn(0, 90.0)),
        (Point3::new(1.0e4, -1.0e4, 500.0), quat_from_euler(0.4, -0.7, 2.1)),
        // Not a rotation: the picks stay those of the plain test.
        (zero, turn(2, 30.0).map(|q| q * 1.05)),
    ];
    let snaps = [("points", PickKinds::POINTS), ("centres", PickKinds::CENTRES), ("edges", PickKinds::EDGES)];
    let views = [
        (Projection::Ortho, 0.0),
        (Projection::Perspective, 0.0),
        (Projection::Perspective, 0.02),
    ];
    let mut seed = 7;
    for (row, (pos, rot)) in poses.into_iter().enumerate() {
        let pose = Location { pos, rot };
        let whole = body(all.clone(), pose);
        assert!(whole.graph.points.len() > 64 && whole.graph.arcs.len() > 64 && whole.graph.edges.len() > 64);
        let alone: Vec<PickBody> = pieces.iter().map(|p| body(p.clone(), pose)).collect();
        assert!(alone.iter().all(|b| b.graph.points.len().max(b.graph.arcs.len()).max(b.graph.edges.len()) <= 64));
        let put = |p: Point3| transform_point(p, pos, rot);
        let placed: Vec<Triangle> = all.iter().map(|t| Triangle::new(put(t.a), put(t.b), put(t.c))).collect();
        let rotation = (rot.iter().map(|v| v * v).sum::<f64>() - 1.0).abs() < 1e-9;
        let mut hits = [0_usize; 4];
        for ray in 0..180 {
            // At a corner, a centre or the middle of an edge, a little beside it.
            let cell = PITCH * f64::from((ray * 7) % CELLS);
            let [x, y, z] = [[0.0, 0.0, 10.0], [25.0, 10.0, 8.0], [6.0, 0.0, 10.0]][ray as usize % 3];
            let near = Point3::new(cell + x + 0.6 * noise(&mut seed), y + 0.6 * noise(&mut seed), z);
            let from = Point3::new(near.x + 60.0 * noise(&mut seed), near.y + 60.0 * noise(&mut seed), 90.0);
            let (o, to) = (put(from), put(near));
            let dir = [to.x - o.x, to.y - o.y, to.z - o.z];
            let len = dir.iter().map(|v| v * v).sum::<f64>().sqrt();
            let mut q = PickQuery {
                ray: PickRay { origin: [o.x, o.y, o.z], dir: dir.map(|v| v / len), projection: Projection::Ortho },
                radius: 0.5,
                radius_per_depth: 0.0,
                kinds: PickKinds::FACES,
                through: false,
            };
            let what = format!("pose {row}, ray {ray}");
            let face = pick_bodies(std::slice::from_ref(&whole), &q).map(|p| p.at);
            // The ray goes to the body through the inverse of a rotation, so
            // only a rotation has the placed facets as its measure.
            let plain = if rotation {
                soup_hit(&placed, q.ray.origin, q.ray.dir).map(|(_, p)| p)
            } else {
                pick_bodies(&alone, &q).map(|p| p.at)
            };
            assert!(same(face, plain), "faces, {what}: {face:?} against {plain:?}");
            hits[3] += usize::from(face.is_some());
            for (view, (projection, per_depth)) in views.into_iter().enumerate() {
                for (tier, (name, kinds)) in snaps.into_iter().enumerate() {
                    for through in [false, true] {
                        (q.ray.projection, q.radius_per_depth, q.kinds, q.through) = (projection, per_depth, kinds, through);
                        let one = pick_bodies(std::slice::from_ref(&whole), &q).map(|p| p.at);
                        let many = pick_bodies(&alone, &q).map(|p| p.at);
                        assert!(same(one, many), "{name}, view {view}, through {through}, {what}: {one:?} against {many:?}");
                        hits[tier] += usize::from(one.is_some());
                    }
                }
            }
        }
        assert!(hits.iter().all(|n| *n > 40), "each kind must hit in pose {row}: {hits:?}");
    }
}

fn same(a: Option<[f64; 3]>, b: Option<[f64; 3]>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-6),
        (None, None) => true,
        _ => false,
    }
}

/// Only as many indexes as the shared graphs are kept, and a mesh that lost
/// its index gets it again.
#[test]
fn the_kept_indexes_have_an_upper_limit() {
    let tris = solids().concat();
    let meshes: Vec<Arc<[Triangle]>> = (0..40).map(|_| Arc::from(tris.clone())).collect();
    let (o, down) = (Point3::new(6.0, 7.0, 30.0), Point3::new(0.0, 0.0, -1.0));
    let count = |m| facets(m, o, down).count();
    let first = count(&meshes[0]);
    assert!(first > 0 && first < tris.len());
    assert!(meshes.iter().all(|m| count(m) == first));
    assert_eq!(MESHES.with(|c| c.borrow().len()), 32);
    assert_eq!(count(&meshes[0]), first);
}

/// An assembly over the limit keeps its direct picks: no job is put out and
/// started again in each frame.
#[test]
fn a_model_over_the_limit_of_jobs_does_not_wait() {
    let t = Triangle::new(Point3::ZERO, Point3::new(1.0, 0.0, 0.0), Point3::new(0.0, 1.0, 0.0));
    let held: Vec<Arc<[Triangle]>> = (0..32).map(|_| Arc::from(vec![t])).collect();
    JOBS.with(|jobs| {
        let done = held.iter().map(|m| Pending { mesh: Arc::downgrade(m), source: None, result: None });
        jobs.borrow_mut().extend(done);
    });
    let large: Arc<[Triangle]> = Arc::from(vec![t; 4096]);
    assert!(!prepare_picks(&large, None));
    assert_eq!(JOBS.with(|jobs| jobs.borrow().len()), 32);
    drop(held);
    assert!(prepare_picks(&large, None), "with room again it is prepared");
}

/// A click made the graph while the job ran: the indexes of the job belong
/// to a graph that nobody reads, and are dropped.
#[test]
fn the_indexes_of_a_job_that_came_second_are_dropped() {
    let tris = Mesh::from_facets(solids().concat()).facets;
    let late = Prepared::build(&tris, None, None);
    let job = Arc::clone(&late.graph);
    let click = Arc::new(feature_graph_in(&tris, None));
    graph_cache::install(&tris, None, &click);
    late.land(&tris, None);
    assert!(!Arc::ptr_eq(&job, &click));
    let kept = [&POINTS, &ARCS, &EDGES].map(|c| c.with(|c| c.borrow().len()));
    assert_eq!(kept, [0, 0, 0]);
    let shown = PickBody::new("part", tris, Location::default());
    assert!(Arc::ptr_eq(&shown.graph, &click));
    assert!(features(&shown, [0.0, 0.0, 30.0], [0.0, 0.0, -1.0], &|_| 0.2, 0).count() > 0);
}
