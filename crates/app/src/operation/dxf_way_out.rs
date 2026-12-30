//! What a refusal of a DXF cut tells the user to do (#9675). Each way out that a text names must
//! end in the right side, also in a plate with holes, with an island, and in a closed frame.
//!
//! Two traps decide the words. One Side of an operation goes to each of its chains, so no text
//! offers it for outlines and holes together. And a drawing that has no open contour any more gives
//! Auto sides again: a closed frame round the part then turns them round (#10159).
//!
//! Provenance: our own words over our own refusals; no vendor material.

macro_rules! frame {
    () => {
        "A closed frame round the part turns the sides round: take it out of the drawing"
    };
}
/// An open line can be a side of an outline, and without it a hole reads as an outside.
macro_rules! no_outline {
    () => {
        "If an open line is no part of an outline, you can take it out of the drawing. "
    };
}

pub(super) const FRAME: &str = frame!();

/// For an unsure side in a 2D Contour: it has a side on each chain, and a Side of the operation.
/// `collect_chains` writes this text; an operation with other settings puts its own in its place.
pub(super) const CONTOUR: &str = concat!(
    "Close the gap in the drawing, or choose Inside or Outside for this chain (per-chain side), or pick the outlines and the holes in \
     two operations, each with its own Side. Outside is for the outlines and the islands that stay, Inside is for the holes. ",
    no_outline!(),
    frame!()
);

/// A Plasma Profile has a side on each chain, and no Side of the operation.
pub(super) const PLASMA: &str = concat!(
    "Close the gap in the drawing, or choose Inside or Outside for this chain (per-chain side). \
     Outside is for the outlines and the islands that stay, Inside is for the holes. ",
    no_outline!(),
    frame!()
);

/// A 2D Chamfer has one Side for all its chains.
pub(super) const CHAMFER: &str = concat!(
    "Close the gap in the drawing, or pick the outlines and the holes in two operations \
     (Outside for the outlines and the islands that stay, Inside for the holes). ",
    no_outline!(),
    frame!()
);
