//! Law (c)'s discs, indexed once per path (#5625) - the same uniform-grid cells as [`super::sample_grid`], inverted so one plane of samples can ask them and then be dropped.

use std::collections::HashMap;

use super::rest::Cut;
use super::sample_grid::{SPAN_LIMIT, cell_index, query_margin};
use crate::geo2d::Point2;

/// One band disc along a move. The spatial index stores its index, not a copy.
pub(super) struct Disc {
    pub pc: Point2,
    pub rad: f64,
    pub r2: f64,
    pub tip: Point2,
    pub kerf2: f64,
    pub h0: f64,
    pub mov: usize,
    pub group: usize,
    pub slot: usize,
    pub upto: usize,
    pub partial: Option<[Cut; 2]>,
}

/// Discs placed in the cells a sample-grid range query would read for
/// each of them. A disc the grid cannot bound is asked of every sample.
/// A sample the grid cannot place is asked of every disc.
pub(super) struct DiscIndex {
    cell: f64,
    discs: Vec<Disc>,
    buckets: HashMap<(i64, i64), Vec<usize>>,
    always: Vec<usize>,
}

impl DiscIndex {
    pub(super) fn new(discs: Vec<Disc>, cell: f64) -> Self {
        let cell = if cell.is_finite() && cell > 0.0 { cell } else { f64::NAN };
        let mut buckets: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
        let mut always = Vec::new();
        for (id, d) in discs.iter().enumerate() {
            let m = query_margin(d.rad, d.pc.x, d.pc.y);
            let lo = (cell_index(d.pc.x - m, cell), cell_index(d.pc.y - m, cell));
            let hi = (cell_index(d.pc.x + m, cell), cell_index(d.pc.y + m, cell));
            let (Some(x0), Some(y0), Some(x1), Some(y1)) = (lo.0, lo.1, hi.0, hi.1) else {
                always.push(id);
                continue;
            };
            if x1.saturating_sub(x0) > SPAN_LIMIT || y1.saturating_sub(y0) > SPAN_LIMIT {
                always.push(id);
                continue;
            }
            for ix in x0..=x1 {
                for iy in y0..=y1 {
                    buckets.entry((ix, iy)).or_default().push(id);
                }
            }
        }
        Self { cell, discs, buckets, always }
    }

    /// Discs whose cell range holds `q`. Cleared into `out`.
    pub(super) fn cover<'a>(&'a self, q: Point2, out: &mut Vec<&'a Disc>) {
        out.clear();
        let (Some(ix), Some(iy)) = (cell_index(q.x, self.cell), cell_index(q.y, self.cell)) else {
            out.extend(self.discs.iter());
            return;
        };
        if let Some(ids) = self.buckets.get(&(ix, iy)) {
            out.extend(ids.iter().filter_map(|&k| self.discs.get(k)));
        }
        out.extend(self.always.iter().filter_map(|&k| self.discs.get(k)));
    }
}
