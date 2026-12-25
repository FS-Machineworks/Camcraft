//! The chain of seats under a fixture (#8329): one rule says when a contact
//! clears a gap.
//!
//! **The rule.** A fixture that rests on something is free of its gaps only
//! when a chain of seats goes from it down to a fixture that stands on the
//! table. In doubt it is held, and the user can confirm the gap.
//!
//! - A fixture stands on the table when it rests on nothing, touches nothing
//!   and has no gap to anything, and when each other such fixture of the same
//!   stack starts at the same height beside it. A pin that hangs in a bore, or
//!   a nut under a plate, is over or in the plan of its plate, so neither ends
//!   a chain. A pin that goes through a plate without a bore does not either.
//! - Two fixtures that each stand over the other one hold each other (a
//!   pallet in its dovetail, a base with a nut under its plate). The part
//!   decides which is the upper one: the one that carries more of it. With no
//!   part on the two it is the one that lies over the other with the larger
//!   area. The lower one is never carried by the upper one.
//! - A clamp and a jaw ([`super::stands`]) end no chain.
//!
//! Provenance: our own design; a graph walk (textbook reachability) over
//! plain shop practice, a stack of workholding that stands on the table.

use super::pair::{self, Dist, Pair};
use super::plan::over;
use super::{CONTACT_TOL, Steel, stands};

/// One of two fixtures is the upper one when its area is this much larger.
const CLEARLY: f64 = 2.0;

/// One judged fixture and what is under it.
#[derive(Default)]
struct Node {
    /// It rests on these.
    seats: Vec<usize>,
    /// It rests on these, touches them, reaches into them or has a gap to them.
    under: Vec<usize>,
    /// These go all the way through it, and it does not rest on them.
    through: Vec<usize>,
    /// The smallest gap.
    gap: Option<(usize, Dist)>,
    /// The budget ended before these were read.
    unread: Vec<usize>,
}

/// A fixture that is held.
pub(super) struct Held {
    pub(super) i: usize,
    pub(super) gap: Option<(usize, f64)>,
    pub(super) unread: Vec<usize>,
    /// It rests on these, and none of them is shown to stand.
    pub(super) rests: Vec<usize>,
}

/// Is the first of two the upper one? `None` when the areas do not say.
fn larger(a: f64, b: f64) -> Option<bool> {
    if a > CLEARLY * b {
        Some(true)
    } else if b > CLEARLY * a {
        Some(false)
    } else {
        None
    }
}

/// `on_part` has the area of the part on each fixture.
fn node(all: &[Steel], on_part: &[f64], i: usize, pairs: &mut usize) -> Node {
    let mut n = Node::default();
    for k in (0..all.len()).filter(|&k| k != i) {
        let (top, low) = (&all[i], &all[k]);
        let turned = pair::can_stand(low, top);
        let Some(here) = pair::read(top, low, turned, pairs) else {
            n.unread.push(k);
            continue;
        };
        let back = if turned && here.area > 0.0 { pair::read(low, top, true, pairs) } else { Some(Pair::default()) };
        let Some(back) = back else {
            n.unread.push(k);
            continue;
        };
        let both = here.area > 0.0 && back.area > 0.0;
        let upper = if both { larger(on_part[i], on_part[k]).or_else(|| larger(here.area, back.area)) } else { Some(true) };
        if upper == Some(false) && back.seat {
            continue; // `low` stands on this one: it is not under it
        }
        if here.seat || here.into || here.gap.is_some() {
            n.under.push(k);
        }
        let (a, b) = (&top.solid, &low.solid);
        if here.into && !here.seat && b.min.z < a.min.z && b.max.z > a.max.z {
            n.through.push(k);
        }
        if here.seat && upper == Some(true) {
            n.seats.push(k);
        }
        if let Some(g) = here.gap
            && n.gap.is_none_or(|(_, old)| g < old)
        {
            n.gap = Some((k, g));
        }
    }
    n
}

/// Each fixture that `next` leads to from `i`, without `i` unless a way goes
/// back to it.
fn reach(nodes: &[Option<Node>], i: usize, next: fn(&Node) -> &[usize]) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::new();
    let mut at = Some(i);
    let mut read = 0;
    while let Some(k) = at {
        for &t in nodes[k].as_ref().map_or(&[][..], next) {
            if !out.contains(&t) {
                out.push(t);
            }
        }
        at = out.get(read).copied();
        read += 1;
    }
    out
}

/// Each fixture that is held, from `first` down. `said` tells if the user
/// confirmed one.
pub(super) fn held(all: &[Steel], on_part: &[f64], first: Vec<usize>, pairs: &mut usize, said: impl Fn(&Held) -> bool) -> Vec<Held> {
    let mut nodes: Vec<Option<Node>> = all.iter().map(|_| None).collect();
    let mut todo = first;
    let mut next = 0;
    while let Some(&i) = todo.get(next) {
        next += 1;
        if !stands(&all[i].def) {
            continue;
        }
        let n = node(all, on_part, i, pairs);
        for &k in n.under.iter().chain(&n.unread) {
            if !todo.contains(&k) {
                todo.push(k);
            }
        }
        nodes[i] = Some(n);
    }

    let hangs = |i: usize| nodes.iter().flatten().any(|n| n.through.contains(&i));
    let on_table = |i: usize| !hangs(i) && nodes[i].as_ref().is_some_and(|n| n.under.is_empty() && n.unread.is_empty());
    let grounded = |i: usize| {
        let ends: Vec<usize> = reach(&nodes, i, |n| &n.under).into_iter().filter(|&k| on_table(k)).collect();
        let beside = |a: &Steel, b: &Steel| (a.solid.min.z - b.solid.min.z).abs() <= CONTACT_TOL && !over(&a.solid, &b.solid);
        reach(&nodes, i, |n| &n.seats).iter().any(|k| ends.contains(k) && ends.iter().all(|e| e == k || beside(&all[*k], &all[*e])))
    };
    let mut out: Vec<Held> = Vec::new();
    for &i in &todo {
        let Some(n) = &nodes[i] else { continue };
        let gap = n.gap.filter(|_| !grounded(i)).map(|(k, g)| (k, g.mm()));
        if gap.is_some() || !n.unread.is_empty() {
            out.push(Held { i, gap, unread: n.unread.clone(), rests: n.seats.clone() });
        }
    }
    // One wrong height makes one hold: a fixture that rests on a held one
    // waits for its answer. When the user confirms the lower one, the upper
    // one is asked with its own distance, so one word never covers two.
    let open: Vec<usize> = out.iter().filter(|h| h.gap.is_some() && !said(h)).map(|h| h.i).collect();
    let below = |i: usize| reach(&nodes, i, |n| &n.seats);
    out.retain(|h| !h.unread.is_empty() || !below(h.i).iter().any(|k| *k != h.i && open.contains(k) && !below(*k).contains(&h.i)));
    out
}
