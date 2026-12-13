//! #6645: setup "Probe work offset" choice adds/removes a leading Probe
//! operation in one undo step.

use camcraft_app::commands::{
    AddTool, CreateOperation, CreateSetup, History, SetSetupProbeWorkOffset, SetSetupWorkOffset, SetStock,
};
use camcraft_app::operation::{Height, OpParams, SrcRef};
use camcraft_app::stock::StockShape;
use camcraft_app::tools::{catalog, Tool, ToolKind};
use camcraft_app::world::new_world;
use camcraft_app::{model, setup};

fn probe_tool() -> Tool {
    let mut t = catalog().into_iter().next().expect("catalog tool").1;
    t.kind = ToolKind::Probe;
    t.corner_r = t.diameter * 0.5;
    t
}

fn face() -> OpParams {
    OpParams::Face {
        floor_stock: 0.0,
        holes: Default::default(),
        blend_turns: false,
        blend_radius: None,
        tilt: None,
        stepover: 3.0,
        clearance_z: Height::fixed(25.0),
        cut_z: Height::fixed(19.5),
        top_z: None,
        stepdown: None,
        feed: 1200.0,
        plunge_feed: 300.0,
        climb: true,
        picks: Default::default(),
    }
}

#[test]
fn probe_work_offset_adds_first_op_and_removes_in_one_undo_step() {
    let world = new_world();
    let mut h = History::default();
    h.execute(
        &world,
        SetStock::new(&world, StockShape::Box { dx: 60.0, dy: 60.0, dz: 20.0 }, Default::default()).expect("stock"),
    );
    h.execute(&world, AddTool::new(&world, "PROBE-1", probe_tool()).expect("probe tool"));
    let em = catalog().into_iter().find(|(n, _)| *n == "EM-0400-2FL").map(|(_, t)| t).expect("endmill");
    h.execute(&world, AddTool::new(&world, "EM-1", em).expect("endmill"));
    h.execute(&world, CreateSetup::new(&world, None, None).expect("setup"));
    h.execute(&world, SetSetupWorkOffset::new(&world, "Setup1", Some(2)).expect("G56"));
    h.execute(&world, CreateOperation::new(&world, "Face1", "EM-1", SrcRef::Stock, face()).expect("face"));

    assert!(!SetSetupProbeWorkOffset::is_enabled(&world, Some("Setup1")));
    h.execute(&world, SetSetupProbeWorkOffset::new(&world, Some("Setup1"), true).expect("enable"));
    assert!(SetSetupProbeWorkOffset::is_enabled(&world, Some("Setup1")));

    let order = setup::operation_order(&world);
    assert_eq!(order.len(), 2);
    assert_eq!(order[1].0, "Face1");
    let probe_op = model::operation_of(&world, &order[0].1).expect("op");
    assert!(matches!(probe_op.params, OpParams::Probe { set_wcs: Some(2), .. }));

    // One undo removes it and restores order.
    h.undo(&world);
    assert!(!SetSetupProbeWorkOffset::is_enabled(&world, Some("Setup1")));
    assert_eq!(setup::operation_order(&world).into_iter().map(|(n, _)| n).collect::<Vec<_>>(), vec!["Face1"]);

    // Redo restores it; disabling removes it in one undo step.
    h.redo(&world);
    assert!(SetSetupProbeWorkOffset::is_enabled(&world, Some("Setup1")));
    h.execute(&world, SetSetupProbeWorkOffset::new(&world, Some("Setup1"), false).expect("disable"));
    assert!(!SetSetupProbeWorkOffset::is_enabled(&world, Some("Setup1")));
    h.undo(&world);
    assert!(SetSetupProbeWorkOffset::is_enabled(&world, Some("Setup1")));
}
