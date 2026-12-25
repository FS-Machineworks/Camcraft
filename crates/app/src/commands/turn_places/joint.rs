//! One command can move several bodies: a model group, or a plate with its
//! riders. Each move states its changes from the document before the command, and
//! an edit holds the whole operation. So the move of a second body wrote its
//! question over the places that went along with the first one (#8952).
//! Provenance: our own command and review note laws.

use std::collections::BTreeMap;

use super::{Changes, LOOSE, State, bodies};
use crate::commands::CommandError;

/// Give the moves of one command the same result for each operation: the places
/// of the body that takes them along, and the question of any of them. Then the
/// order of the bodies decides nothing.
pub(in crate::commands) fn join<'a>(moves: impl IntoIterator<Item = &'a mut Changes>) -> Result<(), CommandError> {
    let mut rows: Vec<_> = moves.into_iter().flat_map(|m| m.0.iter_mut()).collect();
    let mut joined: BTreeMap<String, State> = BTreeMap::new();
    for (name, before, after) in rows.iter().map(|row| &**row) {
        let Some(state) = joined.get_mut(name) else {
            joined.insert(name.clone(), after.clone());
            continue;
        };
        let asks = [&*state, after].iter().any(|s| s.1.needs_review.iter().any(|n| n == LOOSE));
        if after.0 != before.0 {
            if state.0 != before.0 && state.0 != after.0 {
                return Err(CommandError::Invalid(format!("{name}: these places belong to more than one part")));
            }
            *state = after.clone();
        }
        if asks {
            bodies::ask(&mut state.1.needs_review);
        }
    }
    for (name, _, after) in &mut rows {
        if let Some(state) = joined.get(name) {
            *after = state.clone();
        }
    }
    Ok(())
}
