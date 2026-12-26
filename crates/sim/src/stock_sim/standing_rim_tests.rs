//! #9175: what a move meets of the stock beside a block.
//! Provenance: our own block-in-block fixtures.

use super::*;

/// A block of 60 x 60 to Z58, and in its middle the own block of 40 x 40.
fn rim(radius: f64) -> Rim {
    let standing = Dexel::block(-30.0, -30.0, 30.0, 30.0, 58.0, radius * 0.125).expect("grid");
    let own = OwnBlock::Box { lo: Point2::new(-20.0, -20.0), hi: Point2::new(20.0, 20.0) };
    Rim::new(&standing, own, radius).expect("lattice").expect("a rim stands")
}

fn mill(radius: f64, ball: bool) -> RimTool {
    RimTool { atom: Some(RimAtom { ball, cone: None, corner: None, drill: false }), radius, bands: Vec::new() }
}

fn go(kind: MoveKind, from: (f64, f64, f64), to: (f64, f64, f64)) -> Move {
    let p = |(x, y, z)| Point3::new(x, y, z);
    Move::new(kind, p(from), p(to), (kind != MoveKind::Rapid).then_some(500.0))
}

#[test]
fn a_rapid_beside_the_block_meets_the_stock_and_one_in_the_block_does_not() {
    let t = mill(2.0, false);
    let met = |from, to| rim(2.0).take(&go(MoveKind::Rapid, from, to), &t).expect("judged").cut;
    assert_eq!(met((-22.0, -18.0, 60.0), (-22.0, -18.0, 17.0)), Some(58.0));
    assert_eq!(met((-22.0, -18.0, 60.0), (-22.0, -18.0, 58.0)), None, "on the top");
    assert_eq!(met((-18.0, -18.0, 60.0), (18.0, -18.0, 5.0)), None, "tangent to the edge, in the block");
    assert_eq!(met((-18.02, 0.0, 60.0), (-18.02, 0.0, 5.0)), Some(58.0), "a part of one column is stock");
    assert_eq!(met((-32.0, 0.0, 60.0), (-32.0, 0.0, 5.0)), None, "tangent to the outer face");
}

#[test]
fn a_move_back_over_an_own_cut_meets_nothing() {
    for ball in [false, true] {
        let (mut rim, t) = (rim(2.0), mill(2.0, ball));
        let (a, b) = ((-35.0, -25.0, 14.0), (35.0, -25.0, 14.0));
        assert_eq!(rim.take(&go(MoveKind::Feed, a, b), &t).expect("cut").cut, Some(58.0));
        assert_eq!(rim.take(&go(MoveKind::Rapid, b, a), &t).expect("back").cut, None, "ball {ball}");
        let deeper = ((-35.0, -25.0, 13.0), (35.0, -25.0, 13.0));
        assert!(rim.take(&go(MoveKind::Rapid, deeper.0, deeper.1), &t).expect("deeper").cut.is_some(), "ball {ball}");
    }
}

#[test]
fn the_holder_meets_the_stock_beside_a_deep_pocket_of_the_block() {
    let mut t = mill(2.0, false);
    t.bands = vec![HolderBand { above: 40.0, len: 30.0, r: 20.0 }];
    let down = |z| go(MoveKind::Feed, (0.0, -5.0, 60.0), (0.0, -5.0, z));
    assert_eq!(rim(2.0).take(&down(10.0), &t).expect("judged"), RimMet { cut: None, body: Some(58.0) });
    assert_eq!(rim(2.0).take(&down(18.0), &t).expect("judged"), RimMet::default(), "the holder rides on the top");
}

/// The clip reads the centre of a column. A coarse one across the edge of the
/// block lost its part outside.
#[test]
fn a_coarse_column_across_the_edge_loses_no_stock() {
    let mut standing = Dexel::block(-30.0, -30.0, 30.0, 30.0, 58.0, 3.0).expect("grid");
    let own = Dexel::block(-20.0, -20.0, 20.0, 20.0, 15.0, 0.25).expect("own");
    crate::stock_sim::clip_columns_under(&mut standing, &own);
    let own = OwnBlock::Box { lo: Point2::new(-20.0, -20.0), hi: Point2::new(20.0, 20.0) };
    let mut rim = Rim::new(&standing, own, 0.5).expect("lattice").expect("a rim stands");
    let down = go(MoveKind::Rapid, (-20.3, 0.0, 60.0), (-20.3, 0.0, 17.0));
    assert_eq!(rim.take(&down, &mill(0.5, false)).expect("judged").cut, Some(58.0));
}

#[test]
fn no_stock_outside_the_block_gives_no_rim() {
    let standing = Dexel::block(-20.0, -20.0, 20.0, 20.0, 58.0, 0.25).expect("grid");
    let square = OwnBlock::Box { lo: Point2::new(-20.0, -20.0), hi: Point2::new(20.0, 20.0) };
    let round = OwnBlock::Round { center: Point2::new(0.0, 0.0), radius: 30.0 };
    for own in [square, round] {
        assert!(Rim::new(&standing, own, 2.0).expect("lattice").is_none());
    }
}
