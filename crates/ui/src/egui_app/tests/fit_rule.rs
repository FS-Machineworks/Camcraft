//! #6191: the one layout fit rule of the UI tests (the maintainer's
//! decision on #6191). At the minimum window - 1280 x 720 logical px -
//! each window and page keeps its primary actions (OK, Cancel, Apply,
//! Post, Next, Back and the like) and each refusal or Blocked state
//! reachable. The user may scroll the body to reach one. An action that
//! is still hidden or clipped after that scroll fails the rule. Exact
//! positions, row heights and "fits without a scroll" are not pinned.
//! Gate map: covers ui::egui_app (every page and window, through the
//! tests that call it).
//! Provenance: our own test rule over the egui_kittest AccessKit tree; no
//! HSMWorks material involved.

use super::*;

/// The stated minimum window of the rule, in logical px.
pub(super) const MIN_WINDOW: Vec2 = Vec2::new(1280.0, 720.0);

/// Where a reachable action must stand, whole, after the scroll.
pub(super) enum Room {
    /// The window's own screen.
    Screen,
    /// A dock leaf (a page stands in the Properties leaf).
    Leaf(Tab),
    /// A rect the caller read (a floating window, a modal, a card).
    Rect(egui::Rect),
}

/// The rule for the shell: sets the window to [`MIN_WINDOW`], then, for
/// each label, scrolls to it as a user can and asserts that it stands
/// whole on the screen and in `room`.
pub(super) fn reachable_at_min_window(h: &mut Harness<'static, ShellUi>, who: &str, room: Room, labels: &[&str]) {
    h.set_size(MIN_WINDOW);
    h.run_steps(3);
    let rect = match room {
        Room::Screen => h.ctx.content_rect(),
        Room::Leaf(tab) => super::layout::leaf_rect(&h.state().dock, &tab)
            .unwrap_or_else(|| panic!("{who}: the {} leaf is not laid out at {MIN_WINDOW:?}", tab.title())),
        Room::Rect(r) => r,
    };
    assert_reachable(h, who, rect, labels);
}

/// The rule's check in a harness of any state, at the harness's present
/// size: each label is found (by its exact name, else by a name that
/// holds it), scrolled into view, and then stands whole in `room` and on
/// the screen. A primary action that no scroll brings into view fails.
pub(super) fn assert_reachable<S>(h: &mut Harness<'_, S>, who: &str, room: egui::Rect, labels: &[&str]) {
    let screen = h.ctx.content_rect();
    let room = room.intersect(screen).expand(1.0);
    for label in labels {
        if whole_in(h, label, room) {
            continue;
        }
        // Scroll the first copy that shares the room's columns into view,
        // the way the scroll wheel or the keyboard focus moves a body.
        let rects = rects_of(h, label);
        assert!(!rects.is_empty(), "{who}: no widget labelled {label:?} (#6191 rule)");
        let pick = rects.iter().position(|r| r.max.x > room.min.x && r.min.x < room.max.x).unwrap_or(0);
        scroll_to(h, label, pick);
        h.run_steps(3);
        assert!(
            whole_in(h, label, room),
            "{who}: {label:?} {:?} is not reachable in {room:?} at {:?}, even after a scroll (#6191 rule)",
            rects_of(h, label),
            screen.size()
        );
    }
}

/// The rects of every widget with `label`: the exact name first, else
/// each name that holds it.
fn rects_of<S>(h: &Harness<'_, S>, label: &str) -> Vec<egui::Rect> {
    let exact: Vec<egui::Rect> = h.query_all_by_label(label).map(|n| n.rect()).collect();
    if exact.is_empty() {
        h.query_all_by_label_contains(label).map(|n| n.rect()).collect()
    } else {
        exact
    }
}

fn whole_in<S>(h: &Harness<'_, S>, label: &str, room: egui::Rect) -> bool {
    rects_of(h, label).iter().any(|r| r.is_positive() && room.contains_rect(*r))
}

fn scroll_to<S>(h: &Harness<'_, S>, label: &str, pick: usize) {
    if h.query_all_by_label(label).next().is_some() {
        if let Some(n) = h.query_all_by_label(label).nth(pick) {
            n.scroll_to_me();
        }
    } else if let Some(n) = h.query_all_by_label_contains(label).nth(pick) {
        n.scroll_to_me();
    }
}

/// The rule itself: a button deep in a scrolled body is reachable (the
/// user scrolls to it), and so the helper passes it.
#[test]
fn a_button_below_the_fold_of_a_scrolled_body_is_reachable() {
    let mut h = Harness::builder().with_size(MIN_WINDOW).build_ui(|ui| {
        egui::ScrollArea::vertical().show(ui, |ui| {
            for i in 0..120 {
                ui.label(format!("row {i}"));
            }
            let _ = ui.button("Deep apply");
        });
    });
    h.run_steps(2);
    let screen = h.ctx.content_rect();
    let before = h.get_by_label("Deep apply").rect();
    assert!(before.top() > screen.bottom(), "the test body overflows: {before:?}");
    assert_reachable(&mut h, "scrolled body", screen, &["Deep apply"]);
}

/// The rule itself: a primary action drawn below the window, outside any
/// scroll area, can never be reached, and the helper fails it.
#[test]
#[should_panic(expected = "#6191 rule")]
fn a_button_below_the_window_with_no_scroll_fails_the_rule() {
    let mut h = Harness::builder().with_size(MIN_WINDOW).build_ui(|ui| {
        let at = egui::Rect::from_min_size(egui::pos2(20.0, MIN_WINDOW.y + 40.0), egui::vec2(80.0, 24.0));
        let _ = ui.put(at, egui::Button::new("Lost apply"));
    });
    h.run_steps(2);
    let screen = h.ctx.content_rect();
    assert_reachable(&mut h, "clipped footer", screen, &["Lost apply"]);
}
