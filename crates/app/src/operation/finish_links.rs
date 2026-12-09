//! The 3D Finish link certification of #5837: the stock ceiling that
//! `finishing3d::certify_links` reads over the simulated prior stock, and
//! the scoped stamp salt that makes the 3D Finish caches read Stale once.
//! Provenance: our own design (verify's prior-grid rapid check, the #3704
//! staleness law); no vendor material.

use std::hash::Hasher;

use super::OpParams;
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
    pub(super) fn of(prior: Option<&'a Dexel>, r: f64, raw_top_z: f64) -> Self {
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
        let ceil = LinkCeiling::of(None, 3.0, 10.0);
        assert_eq!(ceil.cylinder(Point2::new(0.0, 0.0)), None);
        assert_eq!(ceil.ball(Point2::new(0.0, 0.0)), None);
    }
}
