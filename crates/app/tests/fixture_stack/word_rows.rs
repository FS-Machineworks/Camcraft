//! #8329: a fixture that is over two others with a gap names the two, and the
//! user's word stands for the two. A hold that named only the smaller gap let
//! one confirmation clear the larger one.
//! Provenance: our own fixtures over plain clamping practice.

use super::mesh_rows::bored;
use super::*;

/// A base, a loose dowel 0.1 mm under it, and a plate 2 mm under it.
fn two_gaps(dowel_top: f64) -> (World, History) {
    let (world, mut h) = part(0.0);
    mesh(&world, &mut h, "Base", slab((15.0, 45.0), (9.0, 39.0), (-3.0, 0.0)));
    mesh(&world, &mut h, "Dowel", slab((28.0, 32.0), (22.0, 26.0), (-15.0, dowel_top)));
    mesh(&world, &mut h, "Plate", bored((-25.0, -5.0)));
    (world, h)
}

#[test]
fn a_fixture_over_two_others_names_the_two_gaps_and_the_word_stands_for_the_two() {
    let (world, mut h) = two_gaps(-3.1);
    let of_base = |world: &World| held(world).into_iter().filter(|p| p.contains("fixture 'Base' is")).collect::<Vec<_>>();
    let said = of_base(&world);
    assert!(
        said.len() == 1 && said[0].contains("'Base' is modelled 0.100 mm over fixture 'Dowel'") && said[0].contains("it is 2.000 mm over fixture 'Plate'"),
        "{said:?}"
    );
    let command = ConfirmFixtureGap::new(&world, "Base").expect("confirm");
    let word = command.word().clone();
    assert_eq!(word.over, "Dowel");
    assert!(word.also.len() == 1 && word.also[0].0 == "Plate" && (word.also[0].1 - 2.0).abs() < 1e-9, "{word:?}");
    let read: camcraft_app::fixture_stack::GapWord = serde_json::from_str(&serde_json::to_string(&word).expect("json")).expect("reads back");
    assert_eq!(read, word);
    h.execute(&world, command);
    assert_eq!(of_base(&world), Vec::<String>::new(), "the user saw the two distances");
}

/// The word is for the gaps that were shown: another second gap asks again.
#[test]
fn a_word_does_not_stand_for_a_second_gap_that_it_does_not_name() {
    let (world, _h) = two_gaps(-3.1);
    let word = ConfirmFixtureGap::new(&world, "Base").expect("confirm").word().clone();
    let mut other = word.clone();
    other.also[0].1 += 1.0;
    assert!(word.stands_for(&word) && !word.stands_for(&other) && !other.stands_for(&word));
    other.also.clear();
    assert!(!other.stands_for(&word), "a word from before this change names one gap only");
}
