//! #8755: the probe of "Probe work offset" touches the stock that its setup
//! stands on. A setup that takes what the setup before it leaves kept its own
//! old copy of the block as the target, and the post corrected the work offset
//! to that height, with no message.
//! Gate map: covers app::commands::setup_probe and app::operation::job.
//! Provenance: our own block, our own numbers.

use super::super::{CreateOperation, CreateSetup, GenerateOperation, Height, HeightReference, History, OpParams, OpStatus, SrcRef, add_tool, box_stock, catalog_tool, model, new_world};
use camcraft_app::commands::{ActivateSetup, AddTool, SetSetupProbeWorkOffset, SetSetupStockSource, SetSetupWorkOffset};
use camcraft_app::posting::{self, builtin_post_text};
use camcraft_app::drilling::{CycleChoice, Hole};
use camcraft_app::geo2d::Point2;
use camcraft_app::setup_stock::StockSource;
use flecs_ecs::prelude::World;

/// Setup1 on a block of 60 x 60 x 20, with a Face to `face`, and Setup2 with
/// its probe on the stock of `source`.
fn two(face: Option<f64>, source: StockSource) -> (World, History) {
    let world = new_world();
    let mut h = History::default();
    h.execute(&world, AddTool::new(&world, "PRB-0400", catalog_tool("PRB-0400")).expect("probe tool"));
    add_tool(&world, &mut h, "EM-0400-2FL");
    h.execute(&world, CreateSetup::new(&world, None, None).expect("Setup1"));
    box_stock(&world, &mut h, 60.0, 60.0, 20.0);
    if let Some(z) = face {
        let params = OpParams::Face {
            floor_stock: 0.0, holes: Default::default(), blend_turns: false, blend_radius: None, tilt: None, stepover: 3.0,
            clearance_z: Height::of(HeightReference::TopOfStock, 25.0), cut_z: Height::fixed(z), top_z: None, stepdown: None,
            feed: 1200.0, plunge_feed: 300.0, climb: true, picks: Default::default(),
        };
        h.execute(&world, CreateOperation::new(&world, "Face1", "EM-0400-2FL", SrcRef::Stock, params).expect("face"));
        h.execute(&world, GenerateOperation::new(&world, "Face1").expect("generate the face"));
    }
    h.execute(&world, CreateSetup::new(&world, None, Some("Setup1")).expect("Setup2"));
    if camcraft_app::setup_stock::effective(&world, "Setup2") != Some(source) {
        h.execute(&world, SetSetupStockSource::new(&world, "Setup2", source).expect("the stock source"));
    }
    h.execute(&world, SetSetupWorkOffset::new(&world, "Setup2", Some(1)).expect("G55"));
    h.execute(&world, SetSetupProbeWorkOffset::new(&world, Some("Setup2"), true).expect("the probe"));
    (world, h)
}

fn stock_of_setup1(world: &World, h: &mut History, dz: f64) {
    h.execute(world, ActivateSetup::new(world, Some("Setup1")).expect("Setup1"));
    box_stock(world, h, 60.0, 60.0, dz);
}

/// The height that the post corrects the work offset to.
fn expects(world: &World, h: &mut History) -> Result<f64, String> {
    h.execute(world, GenerateOperation::new(world, "ProbeWCS1").map_err(|e| e.to_string())?);
    posted(world)
}

fn post_of(world: &World) -> Result<String, String> {
    static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let file = std::env::temp_dir().join(format!("camcraft-8755-{}-{n}.nc", std::process::id()));
    let out = posting::post_script(world, &file, builtin_post_text("Fanuc").expect("fanuc")).map_err(|e| e.to_string());
    let _ = std::fs::remove_file(&file);
    out.map(|p| p.program)
}

fn posted(world: &World) -> Result<f64, String> {
    let text = post_of(world)?;
    let z = text.split("#190=#102-").nth(1).expect("the probe corrects Z").lines().next().unwrap_or_default().trim();
    Ok(z.parse().unwrap_or_else(|e| panic!("{z}: {e}")))
}

#[test]
fn the_probe_touches_the_changed_stock_of_the_setup_before_it() {
    let mut bad = Vec::new();
    for dz in [19.6, 10.0, 40.0] {
        let (world, mut h) = two(None, StockSource::FromPrevious);
        assert_eq!(expects(&world, &mut h), Ok(20.0));
        stock_of_setup1(&world, &mut h, dz);
        let e = model::find_by_name(&world, "ProbeWCS1").expect("the probe");
        assert_eq!(camcraft_app::operation::status_of(&world, &e), OpStatus::Stale, "{dz}");
        let got = expects(&world, &mut h);
        if got != Ok(dz) {
            bad.push(format!("stock of {dz}: {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The stock comes through a setup that cuts nothing, and the command that
/// makes the probe reads the same stock as the generation.
#[test]
fn the_probe_reads_the_stock_through_a_setup_with_no_operation() {
    let (world, mut h) = two(None, StockSource::FromPrevious);
    h.execute(&world, SetSetupProbeWorkOffset::new(&world, Some("Setup2"), false).expect("off"));
    h.execute(&world, CreateSetup::new(&world, None, Some("Setup2")).expect("Setup3"));
    h.execute(&world, SetSetupStockSource::new(&world, "Setup3", StockSource::FromPrevious).expect("the stock source"));
    h.execute(&world, SetSetupWorkOffset::new(&world, "Setup3", Some(2)).expect("G56"));
    stock_of_setup1(&world, &mut h, 19.6);
    h.execute(&world, SetSetupProbeWorkOffset::new(&world, Some("Setup3"), true).expect("the probe"));
    let e = model::find_by_name(&world, "ProbeWCS1").expect("the probe");
    let OpParams::Probe { target, .. } = model::operation_of(&world, &e).expect("op").params else { panic!("a probe") };
    assert!((target[2] - 19.6).abs() < 1e-9, "the command: {target:?}");
    assert_eq!(expects(&world, &mut h), Ok(19.6));
}

/// An operation in the setup between makes the program carry the stock. The
/// carry starts on the real block, not on the old copy of the setup between.
#[test]
fn the_probe_reads_the_stock_through_a_setup_with_an_operation() {
    let mut bad = Vec::new();
    for (drill, dz) in [(false, 19.6), (false, 10.0), (false, 40.0), (true, 19.6), (true, 10.0)] {
        let (world, mut h) = two(None, StockSource::FromPrevious);
        if drill {
            h.execute(&world, SetSetupProbeWorkOffset::new(&world, Some("Setup2"), false).expect("off"));
            add_tool(&world, &mut h, "DR-0400");
            h.execute(&world, CreateOperation::new(&world, "Drill2", "DR-0400", SrcRef::Stock, one_hole()).expect("drill"));
        }
        h.execute(&world, CreateSetup::new(&world, None, Some("Setup2")).expect("Setup3"));
        h.execute(&world, SetSetupStockSource::new(&world, "Setup3", StockSource::FromPrevious).expect("the stock source"));
        h.execute(&world, SetSetupWorkOffset::new(&world, "Setup3", Some(2)).expect("G56"));
        h.execute(&world, SetSetupProbeWorkOffset::new(&world, Some("Setup3"), true).expect("the probe"));
        stock_of_setup1(&world, &mut h, dz);
        let probe = if drill { "ProbeWCS1" } else { "ProbeWCS2" };
        for name in [if drill { "Drill2" } else { "ProbeWCS1" }, probe] {
            h.execute(&world, GenerateOperation::new(&world, name).expect("generates"));
        }
        let got = post_of(&world).map(|text| text.rsplit("#190=#102-").next().map(|z| z.lines().next().unwrap_or_default().trim().to_owned()));
        if !matches!(&got, Ok(Some(z)) if z.parse() == Ok(dz)) {
            bad.push(format!("drill={drill} stock of {dz}: {got:?}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Beside the centre, so the touch is on uncut stock.
fn one_hole() -> OpParams {
    let hole = Hole { xy: Point2::new(-15.0, 0.0), radius: 2.0, entry_z: 10.0, floor_z: 8.0, through: false, stepped: false };
    OpParams::Drill {
        break_through: None, break_through_from: Default::default(), clearance_z: Height::of(HeightReference::TopOfStock, 10.0),
        retract_z: Some(Height::of(HeightReference::TopOfStock, 4.0)), top_z: Height::of(HeightReference::TopOfStock, 0.0), bottom_z: None,
        cycle: CycleChoice::Peck, peck: 2.0, dwell: 0.0, feed: 180.0, plunge_feed: 180.0, holes: vec![hole], cross: Vec::new(),
        picks: Default::default(), deep_peck: None,
    }
}

/// What the cuts of Setup1 leave is still the target, and a stock that cannot
/// be carried is refused by its reason.
#[test]
fn the_cuts_of_the_setup_before_it_and_a_refused_carry_are_read() {
    let (world, mut h) = two(Some(19.5), StockSource::FromPrevious);
    assert_eq!(expects(&world, &mut h), Ok(19.5));

    let (world, mut h) = two(None, StockSource::FromPrevious);
    h.execute(&world, SetSetupProbeWorkOffset::new(&world, Some("Setup2"), false).expect("off"));
    h.execute(&world, camcraft_app::commands::SetSetupMachine::builtin(&world, "Setup2", "Tormach 770M").expect("a different machine"));
    let why = SetSetupProbeWorkOffset::new(&world, Some("Setup2"), true).expect_err("no carry").to_string();
    assert!(why.contains("Setup1") && !why.contains("no stock"), "{why}");
}
