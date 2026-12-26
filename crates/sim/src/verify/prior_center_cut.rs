//! Issue #7469: law (d4)'s acquittal of a non-centre-cutting feed plunge
//! that ends over stock the program ahead already cut. Our own design
//! notes; no vendor material consulted.

use super::prior::prior_surface;
use super::types::Warning;

use crate::cl::{MoveKind, Toolpath};
use crate::geo2d::Point2;
use crate::stock_sim::Columns;

/// `warns` without the convictions of law (d4)'s feed plunge of a tool
/// that is not centre-cutting (#7469) that the program ahead of this
/// operation already made safe. Law (d4) reads the real stock under the
/// tool's disc against this op's own rest; the operations ahead of it in
/// the same setup have cut too, and their grid `prior` is the third term
/// of that reading. The conviction stands exactly while the prior surface
/// under the disc is above the descent's tip - metal stands between the
/// tip and the top for a tool with no edge at its centre to cut.
///
/// Read conservatively over the whole footprint, the dive's own rule
/// (the rule of `acquit_by_prior`, in `prior`): the prior surface is the HIGHEST grid column the
/// tool's radius covers, so a hole that clears the disc's core but not
/// its rim keeps the conviction - the rim still has uncut stock, and a
/// tool that does not cut at its centre cannot take it. Cells off the
/// grid are outside the stock (air); a disc that covers no cell, or a
/// cell whose height is not a number, leaves the conviction standing -
/// an unknown prior is the raw stock. A carried stock has no sure grid
/// (#7236), and this finding holds the post, so its conviction stands
/// there as the rapid law's does.
pub fn acquit_center_cut_by_prior(path: &Toolpath, prior: &Columns<'_>, tool_r: f64, z_tol: f64, warns: &mut Vec<Warning>) {
    warns.retain(|w| {
        let Warning::CenterCutPlunge { at } = *w else { return true };
        let Some(m) = path.moves.get(at) else { return true };
        let (dx, dy) = (m.to.x - m.from.x, m.to.y - m.from.y);
        let feed_descent = m.kind != MoveKind::Rapid
            && dx * dx + dy * dy <= z_tol * z_tol
            && m.to.z < m.from.z - z_tol;
        if !feed_descent {
            return true; // not the plunge law's shape: keep the word
        }
        // The `partial_cmp` form is the law's own fail-closed
        // `!(.. <= ..)`: a height no number can read is no acquittal.
        match prior_surface(prior, Point2::new(m.to.x, m.to.y), tool_r) {
            Some(top) => (top - m.to.z).partial_cmp(&z_tol).is_none_or(|o| o.is_gt()),
            None => true,
        }
    });
}

#[cfg(test)]
#[path = "prior_center_cut_tests.rs"]
mod tests;
