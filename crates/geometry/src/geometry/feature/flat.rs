//! Which faces of a smooth weld stand alone, and so what a plain click
//! picks (#5890). Provenance: own rule,
//! general size-ratio reasoning on the mesh; no outside source.
//!
//! The weld joins every facet pair under the crease angle, so a flat top
//! meeting its fillets (each seam a few degrees) welds into one band with
//! the fillet strips and the walls, and a click on the flat selected all
//! of it. A genuine curved wall is many equally narrow strips; a flat
//! face is far wider than the strips around it. A face whose width
//! (2 x area / perimeter) is at least [`FLAT_WIDTH_RATIO`] times the
//! median width of its weld group stands alone and leaves the group; the
//! curved strips left join by connection (`face_patches`). The whole band
//! stays one `tangent_patches` entry: the double-click pick.

use std::collections::HashMap;

use super::{Face, FaceKind, FacetGeom, Features, Loop, LoopKind, Plane, Pos, S};
use std::collections::{BTreeSet, VecDeque};

/// A face this many times wider than the median face of its weld group is a
/// flat of its own. A tessellated cylinder or a coarse dome has near-equal
/// strips (ratio near 1); a flat top beside fillets reaches 10 and more.
pub const FLAT_WIDTH_RATIO: f64 = 4.0;

fn ring_length(verts: &[[f64; 3]], l: &Loop) -> f64 {
    let at = |v: &u32| verts.get(*v as usize).copied();
    let pts: Vec<[f64; 3]> = l.verts.iter().filter_map(at).collect();
    let d = |a: [f64; 3], b: [f64; 3]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
    let mut len: f64 = pts.windows(2).map(|w| d(w[0], w[1])).sum();
    if l.kind != LoopKind::Open
        && let (Some(&a), Some(&b)) = (pts.first(), pts.last())
    {
        len += d(a, b);
    }
    len
}

/// 2 x area / perimeter in mm: the narrow side of a long strip, the
/// half-side of a square. Zero for anything but a measurable planar face.
fn width(features: &Features, f: &Face) -> f64 {
    if f.kind != FaceKind::Planar {
        return 0.0;
    }
    let per: f64 = f.loops.iter().map(|l| ring_length(&features.verts, l)).sum();
    let w = 2.0 * f.area / per;
    if per > 0.0 && w.is_finite() { w } else { 0.0 }
}

fn find(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}

fn root_of(features: &Features, f: &Face) -> Option<u32> {
    f.facets.first().and_then(|&t| features.facet_patch.get(t as usize)).copied()
}

/// Per face index: does it stand alone at width ratio `ratio`? Faces of a
/// weld group other than a lone face are compared with the group's median.
fn standing(features: &Features, ratio: f64) -> Vec<bool> {
    let mut groups: HashMap<u32, Vec<usize>> = HashMap::new();
    for (i, f) in features.faces.iter().enumerate() {
        if let Some(r) = root_of(features, f) {
            groups.entry(r).or_default().push(i);
        }
    }
    let mut flat = vec![false; features.faces.len()];
    for g in groups.values().filter(|g| g.len() > 1) {
        let mut ws: Vec<f64> = g.iter().map(|&i| width(features, &features.faces[i])).collect();
        ws.sort_by(f64::total_cmp);
        let median = ws[(ws.len() - 1) / 2];
        for &i in g {
            flat[i] = median > 0.0 && width(features, &features.faces[i]) >= ratio * median;
        }
    }
    flat
}

/// Per face index: the representative (lowest) face index of its weld
/// component. A flat that stands alone, and a face no other joins, is its
/// own representative. Total on any input: no panic, no float comparison
/// that a NaN could break (a NaN width is 0).
#[must_use]
pub fn weld_keys(features: &Features) -> Vec<u32> {
    weld_keys_at(features, FLAT_WIDTH_RATIO)
}

fn weld_keys_at(features: &Features, ratio: f64) -> Vec<u32> {
    let n = features.faces.len();
    let root = |f: &Face| root_of(features, f);
    let flat = standing(features, ratio);
    let mut parent: Vec<usize> = (0..n).collect();
    for e in &features.edges {
        let fs: Vec<usize> = e.facets[..(e.n_facets as usize).min(3)]
            .iter()
            .filter_map(|&t| features.facet_face.get(t as usize).map(|&f| f as usize))
            .collect();
        for w in fs.windows(2) {
            let (a, b) = (w[0], w[1]);
            let (Some(fa), Some(fb)) = (features.faces.get(a), features.faces.get(b)) else { continue };
            let same = root(fa) == root(fb);
            let free = !flat.get(a).copied().unwrap_or(true) && !flat.get(b).copied().unwrap_or(true);
            if a != b && same && free {
                let (ra, rb) = (find(&mut parent, a), find(&mut parent, b));
                parent[ra.max(rb)] = ra.min(rb);
            }
        }
    }
    (0..n).map(|i| find(&mut parent, i) as u32).collect()
}

/// Lattice steps a vertex may sit off a face's plane and still belong to it:
/// mesher noise, not shape (5 microns at the 1 micron lattice).
const NOISE_STEPS: i128 = 5;

/// Join the exact-plane groups of one smooth patch that are one flat with
/// mesher noise (#6366). A top whose vertices were each evaluated alone sits
/// a lattice step off the plane here and there; exact plane keys then split
/// it into many equal strips, which weld as a curved face. A group joins the
/// cluster of the largest group beside it only when every vertex of it lies
/// within [`NOISE_STEPS`] of that anchor's plane, so the error is bounded by
/// 5 microns and never creeps along a real curve. Provenance: own rule.
pub(super) fn merge_noise(
    mut groups: Vec<Vec<u32>>,
    geoms: &[FacetGeom],
    fv: &[Option<[u32; 3]>],
    lattice: &[Pos],
    root: &[u32],
    pairs: &[(u32, u32)],
) -> Vec<Vec<u32>> {
    groups.sort_by_key(|g| g[0]); // hash order must not pick the anchor
    let n = groups.len();
    let mut gid = vec![usize::MAX; geoms.len()];
    for (i, g) in groups.iter().enumerate() {
        for &t in g {
            gid[t as usize] = i;
        }
    }
    let mut adj: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); n];
    for &(a, b) in pairs {
        let (ga, gb) = (gid[a as usize], gid[b as usize]);
        if ga != gb && root[a as usize] == root[b as usize] {
            adj[ga].insert(gb);
            adj[gb].insert(ga);
        }
    }
    if adj.iter().all(BTreeSet::is_empty) {
        return groups;
    }
    let area = |g: &Vec<u32>| g.iter().map(|&t| geoms[t as usize].area).sum::<f64>();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| area(&groups[b]).total_cmp(&area(&groups[a])).then(a.cmp(&b)));
    let near = |plane: &Plane, g: &Vec<u32>| -> bool {
        let Plane(nv, d) = *plane;
        let m = nv.iter().map(|x| (*x as f64) * (*x as f64)).sum::<f64>().sqrt();
        if !(m > 0.0 && m.is_finite()) {
            return false;
        }
        let limit = (NOISE_STEPS as f64) * m;
        g.iter().all(|&t| {
            fv[t as usize].is_some_and(|row| {
                row.iter().all(|&v| {
                    let p = lattice[v as usize];
                    let dot = nv[0] * p.0 as i128 + nv[1] * p.1 as i128 + nv[2] * p.2 as i128;
                    ((dot - d) as f64).abs() <= limit
                })
            })
        })
    };
    let mut cluster = vec![usize::MAX; n];
    for &seed in &order {
        if cluster[seed] != usize::MAX {
            continue;
        }
        cluster[seed] = seed;
        let Some(plane) = groups[seed].first().and_then(|&t| geoms[t as usize].plane) else { continue };
        let mut tried: BTreeSet<usize> = BTreeSet::new();
        let mut queue: VecDeque<usize> = VecDeque::from([seed]);
        while let Some(cur) = queue.pop_front() {
            for &nb in &adj[cur] {
                if cluster[nb] == usize::MAX && tried.insert(nb) && near(&plane, &groups[nb]) {
                    cluster[nb] = seed;
                    queue.push_back(nb);
                }
            }
        }
    }
    let mut merged: HashMap<usize, Vec<u32>> = HashMap::new();
    for (i, g) in groups.into_iter().enumerate() {
        merged.entry(cluster[i]).or_default().extend(g);
    }
    let mut out: Vec<Vec<u32>> = merged.into_values().collect();
    for g in &mut out {
        g.sort_unstable();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::feature::features_of_facets;
    use crate::geometry::{Point3, Triangle};

    /// A profile in (x, z) extruded 40 along +y, outward winding, flat caps.
    fn extrude(p: &[[f64; 2]]) -> Features {
        let n = p.len();
        let v = |i: usize, y: f64| Point3::new(p[i % n][0], y, p[i % n][1]);
        let mut t = Vec::new();
        for i in 0..n {
            t.push(Triangle::new(v(i, 0.0), v(i, 40.0), v(i + 1, 40.0)));
            t.push(Triangle::new(v(i, 0.0), v(i + 1, 40.0), v(i + 1, 0.0)));
        }
        for k in 1..n - 1 {
            t.push(Triangle::new(v(0, 0.0), v(k, 0.0), v(k + 1, 0.0)));
            t.push(Triangle::new(v(0, 40.0), v(k + 1, 40.0), v(k, 40.0)));
        }
        features_of_facets(&t)
    }

    /// The 40 x 10 plate, top corners rounded r 3 in 6 chords each.
    fn plate() -> Features {
        let step = std::f64::consts::FRAC_PI_2 / 6.0;
        let mut p = vec![[0.0, 0.0], [40.0, 0.0]];
        for k in 0..=6 {
            let a = f64::from(k) * step;
            p.push([37.0 + 3.0 * a.cos(), 7.0 + 3.0 * a.sin()]);
        }
        for k in (0..=6).rev() {
            let a = f64::from(k) * step;
            p.push([3.0 - 3.0 * a.cos(), 7.0 + 3.0 * a.sin()]);
        }
        extrude(&p)
    }

    fn top_of(f: &Features) -> usize {
        f.faces.iter().position(|x| x.normal[2] > 0.99 && (x.offset - 10.0).abs() < 1e-9).expect("the top")
    }

    #[test]
    fn the_flat_stands_alone_at_exactly_its_width_ratio_and_not_above() {
        let f = plate();
        let top = top_of(&f);
        let w_top = width(&f, &f.faces[top]);
        let in_group: Vec<usize> =
            (0..f.faces.len()).filter(|&i| root_of(&f, &f.faces[i]) == root_of(&f, &f.faces[top])).collect();
        let mut gw: Vec<f64> = in_group.iter().map(|&i| width(&f, &f.faces[i])).collect();
        gw.sort_by(f64::total_cmp);
        let ratio = w_top / gw[(gw.len() - 1) / 2];
        assert!(ratio > FLAT_WIDTH_RATIO, "the plate's flat is well over the default: {ratio}");
        assert!(standing(&f, ratio)[top], "at its own ratio it stands (>=)");
        assert!(standing(&f, ratio * (1.0 - 1e-9))[top], "just under it stands");
        assert!(!standing(&f, ratio * (1.0 + 1e-9))[top], "just over it does not");
    }

    #[test]
    fn the_default_ratio_is_four_and_the_flat_keys_apart_from_the_fillets() {
        assert!((FLAT_WIDTH_RATIO - 4.0).abs() < f64::EPSILON);
        let f = plate();
        let top = top_of(&f);
        let keys = weld_keys(&f);
        assert_eq!(keys[top] as usize, top, "the flat is its own key");
        let others = keys.iter().enumerate().filter(|(i, k)| *i != top && **k as usize == top).count();
        assert_eq!(others, 0, "no strip joins the flat");
    }

    #[test]
    fn a_two_face_group_compares_against_its_smaller_face() {
        // A 40 x 10 block whose top edge ramps 20 degrees down over 2 mm: the
        // flat top and the narrow ramp are one smooth group of two.
        let r = 2.0;
        let rise = r * 20.0_f64.to_radians().tan();
        let f = extrude(&[[0.0, 0.0], [40.0, 0.0], [40.0, 10.0 - rise], [38.0, 10.0], [0.0, 10.0]]);
        let top = top_of(&f);
        let keys = weld_keys(&f);
        let ramp = (0..f.faces.len()).find(|&i| f.faces[i].normal[0] > 0.2 && f.faces[i].normal[2] > 0.2).expect("ramp");
        assert_ne!(keys[top], keys[ramp], "the wide flat is not joined to the narrow ramp");
        assert_eq!(keys[ramp] as usize, ramp, "the ramp is a face of its own");
    }

    /// A 60 x 40 x 10 plate whose top (6 x 4 cells) carries mesher noise:
    /// some top vertices sit one lattice step (1 micron) off the plane, as a
    /// tessellator that evaluates each vertex on its own leaves them (#6366).
    fn noisy_plate() -> Features {
        let (nx, ny) = (6usize, 4usize);
        let jitter = |i: usize, j: usize| match (i * 7 + j * 3) % 3 {
            0 => 0.0,
            1 => 1e-6,
            _ => -1e-6,
        };
        let top = |i: usize, j: usize| Point3::new(i as f64 * 10.0, j as f64 * 10.0, 10.0 + jitter(i, j));
        let floor = |i: usize, j: usize| Point3::new(i as f64 * 10.0, j as f64 * 10.0, 0.0);
        let mut t = Vec::new();
        for i in 0..nx {
            for j in 0..ny {
                t.push(Triangle::new(top(i, j), top(i + 1, j), top(i + 1, j + 1)));
                t.push(Triangle::new(top(i, j), top(i + 1, j + 1), top(i, j + 1)));
                t.push(Triangle::new(floor(i, j), floor(i + 1, j + 1), floor(i + 1, j)));
                t.push(Triangle::new(floor(i, j), floor(i, j + 1), floor(i + 1, j + 1)));
            }
        }
        let wall = |a: (usize, usize), b: (usize, usize), t: &mut Vec<Triangle>| {
            t.push(Triangle::new(floor(a.0, a.1), floor(b.0, b.1), top(b.0, b.1)));
            t.push(Triangle::new(floor(a.0, a.1), top(b.0, b.1), top(a.0, a.1)));
        };
        for i in 0..nx {
            wall((i, 0), (i + 1, 0), &mut t);
            wall((i + 1, ny), (i, ny), &mut t);
        }
        for j in 0..ny {
            wall((nx, j), (nx, j + 1), &mut t);
            wall((0, j + 1), (0, j), &mut t);
        }
        features_of_facets(&t)
    }

    fn top_faces(f: &Features) -> Vec<usize> {
        (0..f.faces.len()).filter(|&i| f.faces[i].normal[2] > 0.99 && (f.faces[i].offset - 10.0).abs() < 1e-3).collect()
    }

    #[test]
    fn a_planar_top_with_micron_noise_is_one_face_not_a_curved_patch() {
        let f = noisy_plate();
        let tops = top_faces(&f);
        assert_eq!(tops.len(), 1, "the noisy top is one planar face, got {}", tops.len());
        let patches = crate::geometry::feature::face_patches(&f);
        let id = f.faces[tops[0]].id;
        assert!(patches.iter().all(|p| !p.faces.contains(&id)), "the top is not part of a curved patch");
    }
}
