//! #8085: the steel sweep's short-way fact comes from the machine that
//! the op's setup mounts, read the way posting reads it.
//! Provenance: the shipped microARC file and our own variant of it.

use super::a_turn_short_of;

fn mch(rel: &str) -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(rel);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

#[test]
fn the_mounted_machine_states_whether_a_turn_about_x_posts_short() {
    let world = crate::world::new_world();
    assert!(!a_turn_short_of(&world, None), "no machine: the long way");
    let text = mch("assets/machines/tormach-770mx-microarc4-right.mch");
    let lone_a = crate::machine::parse_mch(&text).expect("parses");
    crate::machine::set(&world, "microarc.mch", Some(&lone_a));
    assert!(a_turn_short_of(&world, None), "a lone A along -X");
    // The same A table carrying a B table along Y: the letters are
    // posted as they come, so B -180 then B 180 turns the long way.
    let mut v: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    let a = v.pointer_mut("/kinematics/default/parts/0/parts/0/parts/0/parts/0").expect("the A");
    a["parts"] = serde_json::json!([{ "id": "tbl", "name": "B", "type": "rotary", "axis": [0.0, 1.0, 0.0] }]);
    let letters = crate::machine::parse_mch(&v.to_string()).expect("parses");
    crate::machine::set(&world, "ab.mch", Some(&letters));
    assert!(!a_turn_short_of(&world, None), "an A table carrying a B table");
}
