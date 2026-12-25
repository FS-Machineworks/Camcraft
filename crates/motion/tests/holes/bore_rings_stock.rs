//! #9019: Rings (the default Bore) rapids into stock that stands over
//! the mouth. The mouth is Top Z; the stock is higher. The first rapid
//! must stop the plunge height above that stock, then the tool feeds
//! down to the mouth. Helical already does this. A stock top at or
//! under the mouth must not move the rapid.
//!
//! Provenance: our own fixture over the kernel's plunge-height law
//! (public RS-274 R-plane practice). No vendor material consulted.
//!
//! Gate map: covers camcraft_motion::machining2d (bore, bore_helix), camcraft_motion::verify.

use camcraft_motion::cl::{Move, MoveKind, Toolpath};
use camcraft_motion::entry::Entry3D;
use camcraft_motion::geo2d::{Loop, Point2, Region};
use camcraft_motion::links::Links;
use camcraft_motion::machining2d::{BoreHole, BoreParams, BoreStrategy, bore};
use camcraft_motion::verify::{Mode, ToolGeom, VerifyContext, Warning, verify};

const MOUTH: f64 = 20.0;
const STOCK: f64 = 25.0;
const CLEAR: f64 = 40.0;

/// The issue's job: Ø20 hole, Ø10 end mill, mouth Z20, stock to Z25.
fn raised(strategy: BoreStrategy) -> BoreParams {
    let mut links = Links::PLANAR;
    links.approach.stock_top = Some(STOCK);
    BoreParams {
        holes: vec![BoreHole {
            xy: Point2::new(0.0, 0.0),
            radius: 10.0,
            top_z: MOUTH,
            floor_z: 0.0,
            through: false,
            stepped: false,
        }],
        tool_diameter: 10.0,
        corner_radius: 0.0,
        stock_to_leave: 0.0,
        stepdown: 10.0,
        through_allowance: 0.0,
        clearance_z: CLEAR,
        retract_z: None,
        feed: 500.0,
        plunge_feed: 250.0,
        climb: true,
        tolerance: 0.01,
        entry: Entry3D::Plunge,
        helix_radius: 1.0,
        links,
        strategy,
    }
}

fn disk(r: f64) -> Region {
    let pts = (0..64)
        .map(|k| {
            let t = std::f64::consts::TAU * f64::from(k) / 64.0;
            Point2::new(r * t.cos(), r * t.sin())
        })
        .collect();
    Region::new(vec![Loop::new(pts).unwrap()]).unwrap()
}

fn rapids_in_stock(t: &Toolpath) -> Vec<usize> {
    let region = disk(10.0);
    let tool = ToolGeom {
        radius: 5.0,
        nose_radius: 0.0,
        flute_len: 30.0,
        shank_radius: 5.0,
        shank_len: 40.0,
        holder_radius: 20.0,
        holder_len: 60.0,
    };
    verify(
        t,
        &VerifyContext {
            region: &region,
            stock: None,
            model: None,
            tool: &tool,
            cutter: None,
            mode: Mode::Area,
            stock_top_z: STOCK,
            clearance_z: CLEAR,
            stock_to_leave: 0.0,
            gouge_tol: 0.01,
            z_tol: 1e-6,
            finish_tol: None,
            fixtures: &[],
            spindle: None,
            ..Default::default()
        },
    )
    .into_iter()
    .filter_map(|w| match w {
        Warning::RapidInStock { at } => Some(at),
        _ => None,
    })
    .collect()
}

fn plunges(t: &Toolpath) -> Vec<&Move> {
    t.moves.iter().filter(|m| m.kind == MoveKind::Plunge).collect()
}

/// #9019: the first rapid stops above the stock (Z25 + the 2 mm plunge),
/// then a feed reaches the mouth. Later levels step from the cut, not
/// from the stock top. The same job's Helical rapid already stops there.
#[test]
fn rings_rapid_stops_above_stock_standing_over_the_hole() {
    let p = raised(BoreStrategy::Rings);
    let plunge_h = p.links.approach.plunge_height;
    assert!((plunge_h - 2.0).abs() < 1e-9, "the default plunge height is 2 mm, got {plunge_h}");
    let stop = STOCK + plunge_h;
    let t = bore(&p).expect("a legal rings bore");
    let down = plunges(&t);
    assert!(down.len() >= 2, "two levels plunge: {:?}", t.moves);
    let warns = rapids_in_stock(&t);
    let under = STOCK - down[0].from.z;
    assert!(
        (down[0].from.z - stop).abs() < 1e-6 && warns.is_empty(),
        "rapid stops Z {:.3}, {under:.3} mm under stock {STOCK} (want {stop}); RapidInStock {warns:?}; first moves {:?}",
        down[0].from.z,
        t.moves.iter().take(4).collect::<Vec<_>>()
    );
    assert!(
        (down[0].to.z - MOUTH).abs() < 1e-6,
        "the feed reaches the mouth Z {MOUTH}, not {}",
        down[0].to.z
    );
    // The next level's rapid reads the cut just made, not the stock top.
    assert!(
        (down[1].from.z - (MOUTH + plunge_h)).abs() < 1e-6,
        "the second rapid starts at the mouth plus the plunge, not the stock: {}",
        down[1].from.z
    );

    // The rings job's 10 mm stepdown is a 17.7 deg helix in this 5 mm
    // radius, which the helix law refuses. A 5 mm pitch is legal, and
    // the rapid stop is the stock plus the plunge, not the pitch.
    let mut helical_p = raised(BoreStrategy::Helical { spring_pass: false });
    helical_p.stepdown = 5.0;
    let helical = bore(&helical_p).expect("a legal helical bore");
    let rapid = helical
        .moves
        .iter()
        .find(|m| m.kind == MoveKind::Rapid && m.to.z < m.from.z - 1e-9)
        .expect("the helical rapid down");
    assert!(
        (rapid.to.z - stop).abs() < 1e-6,
        "helical already stops at {stop}, got {}",
        rapid.to.z
    );
}

/// Stock at or under the mouth is not a higher approach. The rapid stays
/// on the mouth plus the plunge height, the same as with no stock top.
#[test]
fn stock_at_or_under_the_mouth_does_not_move_the_rings_rapid() {
    let mut bare = raised(BoreStrategy::Rings);
    bare.holes[0].top_z = 0.0;
    bare.holes[0].floor_z = -4.0;
    bare.clearance_z = 10.0;
    bare.links.approach.stock_top = None;
    let open = plunges(&bore(&bare).expect("bare")).first().expect("plunge").from.z;
    for stock in [Some(0.0), Some(-3.0)] {
        let mut p = bare.clone();
        p.links.approach.stock_top = stock;
        let z = plunges(&bore(&p).expect("stock")).first().expect("plunge").from.z;
        assert!((z - open).abs() < 1e-6, "stock {stock:?} moved the rapid to {z}, bare is {open}");
    }
}
