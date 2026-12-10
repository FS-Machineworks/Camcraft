//! The law tests of the twisted swarf pose ([`super::stamp_twist`],
//! #5793), on a standing wall whose twist is stated: the pose is the
//! ruling where the flank is developable, the first proved step of the
//! lift ladder where it twists, a named refusal where no step is
//! proved, and no claim at a contact off the flank.
//!
//! Provenance: the fixture `x = y * (z - 2) / c` is the hyperbolic paraboloid
//! of the textbooks (its ruling y = 0 runs along Z, and its normal
//! turns about that ruling at 1/c); our own design notes.

use crate::cl::MoveKind;
use crate::geometry::{Point3, Triangle};
use crate::machining2d::GenError;

use super::stamp::Station;
use super::stamp_link::turn_deg;
use super::stamp_pose::{Mesh, Ruled};
use super::stamp_twist::{column_clear, pose, pose_clear, LIFTS_DEG};

const R: f64 = 3.0;
const TOL: f64 = 0.05;

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3::new(x, y, z)
}

/// A standing wall `x = y * (z - 2) / c` over y in [-10, 10], z in [0, 30]:
/// the line y = 0 is a ruling along Z, and the normal turns about it
/// at `1/c` per mm where the ball rests (z = 2). `c = inf` is the
/// plane x = 0.
fn wall(c: f64) -> Vec<Triangle> {
    let v = |i: usize, j: usize| {
        let (y, z) = (-10.0 + i as f64, j as f64);
        p(y * (z - 2.0) / c, y, z)
    };
    let mut t = Vec::new();
    for i in 0..20 {
        for j in 0..30 {
            let (a, b, cc, d) = (v(i, j), v(i + 1, j), v(i + 1, j + 1), v(i, j + 1));
            t.push(Triangle::new(a, b, cc));
            t.push(Triangle::new(a, cc, d));
        }
    }
    t
}

/// The law's read of the station whose ball rests on the ruling y = 0
/// at z = 2 with contact normal `n`, the ruling `d` stated.
fn read(c: f64, n: Point3, d: [f64; 3]) -> Result<Option<[f64; 3]>, GenError> {
    let facets = wall(c);
    let boxes: Vec<[f64; 6]> = facets
        .iter()
        .map(|f| {
            [
                f.a.x.min(f.b.x.min(f.c.x)),
                f.a.y.min(f.b.y.min(f.c.y)),
                f.a.z.min(f.b.z.min(f.c.z)),
                f.a.x.max(f.b.x.max(f.c.x)),
                f.a.y.max(f.b.y.max(f.c.y)),
                f.a.z.max(f.b.z.max(f.c.z)),
            ]
        })
        .collect();
    let mesh = Mesh::new(&facets, &boxes);
    let to = p(R * n.x, R * n.y, 2.0 + R * n.z);
    let s = Station { kind: MoveKind::Feed, feed: Some(800.0), from: p(to.x, to.y - 1.0, to.z), to, mv: 7 };
    let rl = Ruled { dir: p(1.0, 0.0, 0.0), ruled: &[], twist: &[], tol: TOL };
    pose(&s, &mesh, R, rl, n, d, [0.0, 0.0, 1.0], None)
}

/// The contact normal of the wall on its ruling at z = 2, whatever
/// its twist: the wall turns about that point.
fn normal() -> Point3 {
    p(1.0, 0.0, 0.0)
}

#[test]
fn on_a_flank_with_no_twist_the_pose_is_the_ruling_itself() {
    let a = read(f64::INFINITY, normal(), [0.0, 0.0, 1.0]).unwrap().expect("a flank contact poses");
    assert_eq!(a, [0.0, 0.0, 1.0]);
    // A ruling stated pointing down is the same line: the pose is up.
    let b = read(f64::INFINITY, normal(), [0.0, 0.6, -0.8]).unwrap().expect("a flank contact poses");
    assert!(turn_deg(b, [0.0, -0.6, 0.8]) < 1e-9, "got {b:?}");
}

#[test]
fn a_twisted_flank_lifts_the_pose_by_the_first_proved_step_of_the_ladder() {
    // 1/40 rad/mm over 28 mm of ruling: the unlifted flank stands
    // r(1 - cos(atan(28/40))) = 0.54 mm in the wall at its top.
    let (n, d) = (normal(), [0.0, 0.0, 1.0]);
    let a = read(40.0, n, d).unwrap().expect("a flank contact poses");
    let off = turn_deg(a, d);
    assert!(LIFTS_DEG[1..].iter().any(|l| (off - l).abs() < 1e-6), "the lift {off} deg is no step of the ladder");
    // The lift is toward the contact normal, off the wall.
    assert!(a[0] * n.x + a[1] * n.y + a[2] * n.z > 0.0, "the pose leans into the wall: {a:?}");
    assert!(off >= 1.0, "a lift of {off} deg cannot clear a 0.54 mm twist error");
}

#[test]
fn a_twist_no_lift_of_the_ladder_clears_refuses_by_name() {
    // 1/3 rad/mm: three millimetres up the ruling the normal has
    // turned 45 degrees; the lift that clears it is near 17 degrees,
    // past the ladder.
    match read(3.0, normal(), [0.0, 0.0, 1.0]) {
        Err(GenError::Invalid(s)) => {
            assert!(s.contains("twisted") && s.contains("refused") && s.contains("move 7"), "got {s}");
        }
        other => panic!("a flank in the wall was answered with {other:?}"),
    }
}

/// #6023 quick pass, item 1: a rim point `Q` that stands `2.9503 mm`
/// from the ball centre (the ball is within the `0.05 mm` tolerance)
/// but `2.937 mm` from the flank at `s = 0.28` - `0.063 mm` inside it,
/// between the centre and the first sample (`s_1 = 13/17 = 0.765`,
/// where `Q` stands `2.977 >= 2.975`). A far facet at z = 10 sets the
/// column's exit at 13 mm, the reviewer's own numbers.
fn first_stretch_fixture() -> (Vec<Triangle>, Vec<[f64; 6]>) {
    let q = p(2.937, 0.0, 0.280);
    let facets = vec![
        Triangle::new(p(q.x, -0.001, q.z), p(q.x, 0.001, q.z), p(q.x + 0.001, 0.0, q.z)),
        Triangle::new(p(20.0, -0.5, 10.0), p(20.0, 0.5, 10.0), p(20.5, 0.0, 9.5)),
    ];
    let boxes = facets
        .iter()
        .map(|f| {
            [
                f.a.x.min(f.b.x.min(f.c.x)),
                f.a.y.min(f.b.y.min(f.c.y)),
                f.a.z.min(f.b.z.min(f.c.z)),
                f.a.x.max(f.b.x.max(f.c.x)),
                f.a.y.max(f.b.y.max(f.c.y)),
                f.a.z.max(f.b.z.max(f.c.z)),
            ]
        })
        .collect();
    (facets, boxes)
}

#[test]
fn the_column_proof_covers_the_stretch_before_its_first_sample() {
    let (facets, boxes) = first_stretch_fixture();
    let mesh = Mesh::new(&facets, &boxes);
    assert!(!column_clear(p(0.0, 0.0, 0.0), [0.0, 0.0, 1.0], R, TOL, &mesh), "a flank 0.063 mm in the part at s = 0.28 was proved in air");
}

#[test]
fn every_pose_of_a_twisted_region_answers_to_the_column_proof() {
    // #6023 quick pass, item 2: the hold, the fallback and the facet
    // ruling read `pose_clear`. Since #6021 it is the every-point column
    // proof on a developable region and on a twisted one alike: neither
    // rests on the half-radius samples, which miss Q on this fixture.
    let (facets, boxes) = first_stretch_fixture();
    let mesh = Mesh::new(&facets, &boxes);
    let twist = [Some([0.0, 0.0, 1.0])];
    let c = p(0.0, 0.0, 0.0);
    let developable = Ruled { dir: p(0.0, 1.0, 0.0), ruled: &[], twist: &[], tol: TOL };
    let twisted = Ruled { twist: &twist, ..developable };
    assert!(!pose_clear(c, [0.0, 0.0, 1.0], R, developable, &mesh), "a developable region's pose rested on the half-radius samples");
    assert!(!pose_clear(c, [0.0, 0.0, 1.0], R, twisted, &mesh), "a twisted region's pose rested on the half-radius samples");
    // With the rim point gone the same column is in air on both.
    let (far, far_boxes) = (&facets[1..], &boxes[1..]);
    let air = Mesh::new(far, far_boxes);
    assert!(pose_clear(c, [0.0, 0.0, 1.0], R, developable, &air) && pose_clear(c, [0.0, 0.0, 1.0], R, twisted, &air));
}

#[test]
fn a_contact_off_the_flank_leaves_the_pose_to_the_lean_law() {
    // The ruling seen 37 degrees off the tangent plane (an edge under
    // the ball): no claim, and no refusal either.
    let got = read(f64::INFINITY, p(0.8, 0.0, 0.6), [0.0, 0.0, 1.0]).unwrap();
    assert!(got.is_none(), "an edge contact was posed on the ruling: {got:?}");
}
