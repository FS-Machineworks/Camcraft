//! #8085: which machines post a turn of the part about X the short way
//! round, read from the machine definition the way posting reads it
//! (`parse_mch`, then the post script's rotaries). The verify sweep
//! crosses the pose law's B seam (B -180 and B 180, one pose) the short
//! way only on these machines; on any other it keeps the canonical
//! letters, the long way through B 0 that a post writing B as it comes
//! turns.
//!
//! Gate map: covers machine::tilt_chain (posts_a_turn_short),
//! cl::tilt_chain (posts_a_turn_short).
//! Provenance: the shipped machine files and our own variants of them.

use camcraft_post::machine::{parse_mch, tilt_chain, tilt_chain::posts_a_turn_short};
use serde_json::{Value, json};

use super::tilt_chain_joints::read;

fn short(rel: &str) -> bool {
    posts_a_turn_short(&parse_mch(&read(rel)).unwrap_or_else(|e| panic!("{rel}: {e}")))
}

/// The microARC-right unit (a lone A along -X on the table) with a B
/// table along Y added: `nest` "b_on_a" puts B on the A (A carries B,
/// the pose law's `Letters` nest), "a_on_b" puts the A on the B.
fn table_table(nest: &str) -> String {
    let mut v: Value = serde_json::from_str(&read("assets/machines/tormach-770mx-microarc4-right.mch")).expect("JSON");
    let sld = v.pointer_mut("/kinematics/default/parts/0/parts/0/parts/0").expect("the X slide");
    let a = sld["parts"][0].clone();
    let b = json!({ "id": "tbl", "name": "B", "type": "rotary", "axis": [0.0, 1.0, 0.0] });
    sld["parts"][0] = match nest {
        "b_on_a" => {
            let mut a = a;
            a["parts"] = json!([b]);
            a
        }
        _ => {
            let mut b = b;
            b["parts"] = json!([a]);
            b
        }
    };
    v.to_string()
}

#[test]
fn a_lone_a_along_x_posts_the_turn_short() {
    for m in [
        "assets/machines/tormach-770mx-microarc4-right.mch",
        "assets/machines/tormach-770mx-microarc4.mch",
        "assets/machines/haas-vf2-hrt210.mch",
        "assets/machines/linuxcnc-4axis.mch",
    ] {
        assert!(short(m), "{m}");
    }
}

#[test]
fn an_a_outer_pair_posts_the_turn_short() {
    assert!(short("assets/machines/tilthead.mch"), "the tilt head: A carries B");
    let m = parse_mch(&table_table("a_on_b")).expect("parses");
    assert!(posts_a_turn_short(&m), "a B table carrying the A table");
}

/// The review's case: an A table along X carrying a B table along Y,
/// both turning the part. `Chain::solve` posts the letters as they come
/// (B -180 then B 180), so the B table turns the long way.
#[test]
fn a_letters_table_table_pair_keeps_the_long_way() {
    let m = parse_mch(&table_table("b_on_a")).expect("parses");
    assert!(tilt_chain::of_machine(&m).has_pair(), "the A/B pair is read");
    assert!(!posts_a_turn_short(&m));
}

#[test]
fn no_rotary_a_c_rotary_or_a_lone_b_keeps_the_long_way() {
    for m in ["assets/machines/3axis-vmc.mch", "assets/machines/millturn.mch", "assets/machines/ac-trunnion-mach4.mch"] {
        assert!(!short(m), "{m}");
    }
    let mut v: Value = serde_json::from_str(&read("assets/machines/tormach-770mx-microarc4-right.mch")).expect("JSON");
    let a = v.pointer_mut("/kinematics/default/parts/0/parts/0/parts/0/parts/0").expect("the A");
    a["name"] = json!("B");
    a["axis"] = json!([0.0, 1.0, 0.0]);
    assert!(!posts_a_turn_short(&parse_mch(&v.to_string()).expect("parses")), "a lone B table");
    // The tilt head (A outer, short alone) with a C table under the part.
    let mut t: Value = serde_json::from_str(&read("assets/machines/tilthead.mch")).expect("JSON");
    let y = t.pointer_mut("/kinematics/default/parts/0/parts/0/parts/0").expect("the Y slide");
    y["parts"] = json!([{ "id": "ctbl", "name": "C", "type": "rotary", "axis": [0.0, 0.0, 1.0] }]);
    let m = parse_mch(&t.to_string()).expect("parses");
    assert!(tilt_chain::of_machine(&m).has_pair(), "the A/B pair is read");
    assert!(!posts_a_turn_short(&m), "an A/B head over a C table");
}
