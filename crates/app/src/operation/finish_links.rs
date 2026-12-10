//! The 3D Finish link certification of #5837: the stock ceiling that
//! `finishing3d::certify_links` reads over the simulated prior stock, and
//! the scoped stamp salt that makes the 3D Finish caches read Stale once.
//! Provenance: our own design (verify's prior-grid rapid check, the #3704
//! staleness law); no vendor material.

use std::hash::Hasher;

use super::OpParams;
use super::drill_prior::PriorCell;
use crate::cl::Toolpath;
use crate::finishing3d::{self, Finish3DParams};
use crate::geo2d::{Point2, Region};
use crate::geometry::Triangle;
use crate::stock_sim::{Columns, Dexel};

/// Written into the digest of a 3D Finish operation only: its links,
/// plunges and under-plane retracts read the simulated prior stock now.
pub(super) const SALT: &[u8] = b"finish3d-links-retract-5837";

/// The salt, for a 3D Finish operation only.
pub(super) fn write(params: &OpParams, h: &mut std::hash::DefaultHasher) {
    if matches!(params, OpParams::Finish3D { .. }) {
        h.write(SALT);
    }
}

/// The remaining-stock ceiling of one 3D Finish run: the prior grid's
/// columns (none when no prior operation left a grid), the tool radius
/// and the raw stock top.
pub(super) struct LinkCeiling<'a> {
    cols: Option<Columns<'a>>,
    r: f64,
    raw_top_z: f64,
}

impl<'a> LinkCeiling<'a> {
    /// The ceiling reads the SURE grid (#6224), the grid that
    /// `clearance_stock::acquit` judges the rapids on: a centre-sampled
    /// grid hides a ridge narrower than its cell, and a link placed over
    /// it is convicted by the verify law.
    pub(super) fn of(prior: &'a mut PriorCell, r: f64, raw_top_z: f64) -> Self {
        Self::of_grid(prior.sure(), r, raw_top_z)
    }

    fn of_grid(prior: Option<&'a Dexel>, r: f64, raw_top_z: f64) -> Self {
        Self { cols: prior.map(Columns::of_grid), r, raw_top_z }
    }

    /// The rapid ceiling reads the same capsule as the verify's prior-grid
    /// rapid check: the tool radius padded by one cell diagonal (#5873).
    /// A narrower read gives a low link that verify convicts.
    fn cylinder(&self, q: Point2) -> Option<f64> {
        let c = self.cols.as_ref()?;
        crate::verify::prior_surface(c, q, self.r + c.cell() * std::f64::consts::SQRT_2)
    }

    fn ball(&self, q: Point2) -> Option<f64> {
        crate::verify::prior_ball_surface(self.cols.as_ref()?, q, self.r)
    }

    /// `path` with its links certified against this ceiling.
    pub(super) fn certify(&self, path: Toolpath, drive: &[Triangle], fp: &Finish3DParams, clip: Option<&Region>) -> Toolpath {
        let (cyl, ball) = (|q| self.cylinder(q), |q| self.ball(q));
        let stock = finishing3d::StockCeiling { cylinder_at: &cyl, ball_at: &ball, raw_top_z: self.raw_top_z };
        finishing3d::certify_links(path, drive, fp, &stock, clip, camcraft_motion::approach::DEFAULT_PLUNGE_HEIGHT)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_salt_is_for_3d_finish_only() {
        let digest = |kind: super::super::OpType| {
            let mut h = std::hash::DefaultHasher::new();
            write(&super::super::seed_params(kind.ordinal()), &mut h);
            h.finish()
        };
        let (mut salted, empty) = (std::hash::DefaultHasher::new(), std::hash::DefaultHasher::new().finish());
        salted.write(SALT);
        assert_eq!(digest(super::super::OpType::Finish3D), salted.finish());
        assert_eq!(digest(super::super::OpType::Contour), empty);
        assert_eq!(digest(super::super::OpType::Drill), empty);
    }

    #[test]
    fn no_prior_grid_reads_no_ceiling() {
        let mut none = PriorCell::of_grids(None, None);
        let ceil = LinkCeiling::of(&mut none, 3.0, 10.0);
        assert_eq!(ceil.cylinder(Point2::new(0.0, 0.0)), None);
        assert_eq!(ceil.ball(Point2::new(0.0, 0.0)), None);
    }

    /// A block topped at 10 on a 0.25 cell, cut down to 2 for every
    /// column whose centre lies at `x < edge` (a slab cut): a step at
    /// `edge`.
    fn step_at(edge: f64) -> Dexel {
        let mut d = Dexel::block(-10.0, -10.0, 10.0, 10.0, 10.0, 0.25).expect("block");
        let x = edge - 20.0;
        d.cut_chord(crate::geometry::Point3::new(x, -100.0, 2.0), crate::geometry::Point3::new(x, 100.0, 2.0), 20.0);
        d
    }

    /// Review 6272103185: the ceiling's disc is the tool radius padded by
    /// one whole cell diagonal (#5873). The first standing column centre
    /// (3.375, 0.125) is 3.275 from `q` - past the bare radius 3 and past
    /// a half-diagonal pad (3.177), inside the full one (3.354).
    #[test]
    fn the_cylinder_reads_a_step_one_cell_diagonal_past_the_radius() {
        let dex = step_at(3.25);
        let ceil = LinkCeiling::of_grid(Some(&dex), 3.0, 10.0);
        let q = Point2::new(0.1, 0.125);
        let cols = Columns::of_grid(&dex);
        assert!(crate::verify::prior_surface(&cols, q, 3.0).is_some_and(|z| z < 2.5), "the bare disc misses the step");
        let top = ceil.cylinder(q);
        assert!(top.is_some_and(|z| z > 9.5), "the padded disc reads the step: {top:?}");
    }

    /// #6224: the ceiling reads the sure grid that the verify law judges
    /// the links on, not the centre grid.
    #[test]
    fn the_ceiling_reads_the_sure_grid() {
        let (air, stock) = (step_at(20.0), step_at(-20.0));
        let mut prior = PriorCell::of_grids(Some(air), Some(stock));
        let top = LinkCeiling::of(&mut prior, 3.0, 10.0).cylinder(Point2::new(0.0, 0.0));
        assert!(top.is_some_and(|z| z > 9.5), "the sure grid's stock stands under the link: {top:?}");
    }
}
