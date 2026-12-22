//! #8143: a feed and posted speed pair over the cutting-data table shows
//! before any post: Review up to twice the limit, Post refused above it,
//! each with an Issues row that names the factor, the table and the tool.
//! Provenance: our own page law over `camcraft_app::chip_pair`.

use camcraft_app::commands::{AddTool, CreateOperation, EditOperationParams, GenerateOperation, SetStock, SetWorkMaterial};
use camcraft_app::model;
use camcraft_app::operation::{Height, OpParams, SrcRef};
use camcraft_app::stock::StockShape;
use camcraft_app::tools::{WorkMaterial, catalog};

use crate::egui_app::issues_card::rows::collect;
use crate::operation_state::{OperationState, Word};
use crate::state::State;

fn face(feed: f64) -> OpParams {
    OpParams::Face {
        floor_stock: 0.0, holes: Default::default(), blend_turns: false, blend_radius: None, tilt: None, stepover: 3.0,
        clearance_z: Height::fixed(25.0), cut_z: Height::fixed(19.5), top_z: Some(Height::fixed(20.0)), stepdown: Some(0.5),
        feed, plunge_feed: 300.0, climb: true, picks: Default::default(),
    }
}

fn state_with(material: WorkMaterial) -> State {
    let mut st = State::new();
    let tool = catalog().into_iter().find(|(n, _)| *n == "EM-0400-2FL").map(|(_, t)| t).expect("catalog tool");
    st.history.execute(&st.world, AddTool::new(&st.world, "EM-0400-2FL", tool).expect("tool"));
    st.history.execute(&st.world, SetStock::new(&st.world, StockShape::Box { dx: 60.0, dy: 60.0, dz: 20.0 }, Default::default()).expect("stock"));
    st.history.execute(&st.world, CreateOperation::new(&st.world, "Face1", "EM-0400-2FL", SrcRef::Stock, face(1200.0)).expect("face"));
    st.history.execute(&st.world, SetWorkMaterial::new(&st.world, Some(material)).expect("material"));
    st.history.execute(&st.world, GenerateOperation::new(&st.world, "Face1").expect("generate"));
    st
}

fn word(st: &State) -> Word {
    let e = model::find_by_name(&st.world, "Face1").expect("op");
    OperationState::of(&st.world, &e).word
}

#[test]
fn a_pair_up_to_twice_the_table_reads_review_with_an_issues_row_and_the_post_goes_on() {
    // The shipped EM-0400-2FL at the seed feed 1200 in aluminium: x1.50.
    let st = state_with(WorkMaterial::Aluminium6061);
    eprintln!("aluminium: word {:?}", word(&st));
    assert_eq!(word(&st), Word::Review);
    let rows = collect(&st);
    assert!(rows.iter().any(|r| r.cause.contains("Chip load x1.50 of the Aluminium 6061 table for EM-0400-2FL")), "{:?}", rows.iter().map(|r| &r.cause).collect::<Vec<_>>());
    let nc = std::env::temp_dir().join(format!("cc8143-ui-{}.nc", std::process::id()));
    camcraft_app::posting::post_setup(&st.world, &nc).expect("a pair at x1.5 posts");
    let _ = std::fs::remove_file(&nc);
}

#[test]
fn a_pair_over_twice_the_table_reads_post_refused_before_any_post() {
    let mut st = state_with(WorkMaterial::MildSteel);
    let mut p = model::find_by_name(&st.world, "Face1").and_then(|e| model::operation_of(&st.world, &e)).expect("op").params;
    if let OpParams::Face { feed, .. } = &mut p {
        *feed = 16000.0;
    }
    st.history.execute(&st.world, EditOperationParams::new(&st.world, "Face1", p).expect("typed feed"));
    st.history.execute(&st.world, GenerateOperation::new(&st.world, "Face1").expect("regenerate"));
    eprintln!("steel, feed 16000: word {:?}", word(&st));
    assert_eq!(word(&st), Word::PostRefused);
    let rows = collect(&st);
    assert!(rows.iter().any(|r| r.cause.contains("Chip load x25.00 of the Mild steel table for EM-0400-2FL")), "{:?}", rows.iter().map(|r| &r.cause).collect::<Vec<_>>());
}
