//! Provenance: which holes of a level's forbidden-center region the ring ladder rides for finishing3d::rings (#5696).

use crate::geo2d::Loop;
use crate::geometry::Point3;

use super::super::grid::SupSet;
use super::super::support::{closest_pt_tri, column_clear};

/// Above this sky-normal height a facet is a flat or a gentle slope, not
/// the wall or the chamfer of an opening.
const WALL_MZ: f64 = 0.95;

/// Whether a ball centered at `c`, a radius off the model, rests on a
/// FACE that is not a flat: its nearest facet is met along that facet's
/// own normal (a wall, a chamfer). A ball that only leans on an edge -
/// the rim of a hole it cannot enter, the lip of a pocket - meets no
/// facet that way.
fn rests_on_a_wall(c: Point3, sups: &SupSet) -> bool {
    let mut best: Option<(f64, bool)> = None;
    for s in sups.near(c.x, c.y) {
        if c.x < s.xmin || c.x > s.xmax || c.y < s.ymin || c.y > s.ymax {
            continue;
        }
        let q = closest_pt_tri(c, &s.tri);
        let (dx, dy, dz) = (c.x - q.x, c.y - q.y, c.z - q.z);
        let d2 = dx * dx + dy * dy + dz * dz;
        if best.is_none_or(|(b, _)| d2 < b) {
            let ml = (s.m.x * s.m.x + s.m.y * s.m.y + s.m.z * s.m.z).sqrt().max(1e-12);
            let along = (dx * s.m.x + dy * s.m.y + dz * s.m.z).abs() / (d2.sqrt().max(1e-12) * ml);
            best = Some((d2, along >= 0.99 && s.m.z / ml <= WALL_MZ));
        }
    }
    best.is_some_and(|(_, wall)| wall)
}

/// Whether the hole `l` of a level's forbidden-center region, at center
/// height `cz`, stands in open air: the wall of a pocket or a cavity the
/// ball fits into, the chamfer round its mouth. A center reached down a
/// clear column came through air and touches the surface from outside -
/// the entry law's own certificate. A buried wavefront has no such
/// station (every column leaves through the solid's own skin). So a hole
/// is kept when a sampled station answers the column law AND one rests
/// on a wall or a chamfer: a ball that only leans on a rim - a hole it
/// cannot enter, the lip of a pocket - finishes nothing.
pub(super) fn in_open_air(l: &Loop, cz: f64, col_top: f64, col_lim: f64, sups: &SupSet) -> bool {
    let pts = l.points();
    let some = |n: usize| pts.iter().step_by((pts.len() / n).max(1));
    some(8).any(|q| column_clear(q.x, q.y, cz, col_top, col_lim, sups))
        && some(16).any(|q| rests_on_a_wall(Point3::new(q.x, q.y, cz), sups))
}
