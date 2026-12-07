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

use super::{Face, FaceKind, Features, Loop, LoopKind};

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

/// Per face index: the representative (lowest) face index of its weld
/// component. A flat that stands alone, and a face no other joins, is its
/// own representative. Total on any input: no panic, no float comparison
/// that a NaN could break (a NaN width is 0).
#[must_use]
pub fn weld_keys(features: &Features) -> Vec<u32> {
    let n = features.faces.len();
    let root_of = |f: &Face| f.facets.first().and_then(|&t| features.facet_patch.get(t as usize)).copied();
    let mut groups: HashMap<u32, Vec<usize>> = HashMap::new();
    for (i, f) in features.faces.iter().enumerate() {
        if let Some(r) = root_of(f) {
            groups.entry(r).or_default().push(i);
        }
    }
    let mut flat = vec![false; n];
    for g in groups.values().filter(|g| g.len() > 1) {
        let mut ws: Vec<f64> = g.iter().map(|&i| width(features, &features.faces[i])).collect();
        ws.sort_by(f64::total_cmp);
        let median = ws[(ws.len() - 1) / 2];
        for &i in g {
            flat[i] = median > 0.0 && width(features, &features.faces[i]) >= FLAT_WIDTH_RATIO * median;
        }
    }
    let mut parent: Vec<usize> = (0..n).collect();
    for e in &features.edges {
        let fs: Vec<usize> = e.facets[..(e.n_facets as usize).min(3)]
            .iter()
            .filter_map(|&t| features.facet_face.get(t as usize).map(|&f| f as usize))
            .collect();
        for w in fs.windows(2) {
            let (a, b) = (w[0], w[1]);
            let (Some(fa), Some(fb)) = (features.faces.get(a), features.faces.get(b)) else { continue };
            let same = root_of(fa) == root_of(fb);
            let free = !flat.get(a).copied().unwrap_or(true) && !flat.get(b).copied().unwrap_or(true);
            if a != b && same && free {
                let (ra, rb) = (find(&mut parent, a), find(&mut parent, b));
                parent[ra.max(rb)] = ra.min(rb);
            }
        }
    }
    (0..n).map(|i| find(&mut parent, i) as u32).collect()
}
