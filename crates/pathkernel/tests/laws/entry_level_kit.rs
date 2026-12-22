//! #4629: `kit::run` level-move pins and vertex-crossing probes for
//! `entry::level`.

use super::common::curve;
use super::entry_level::{choice, cross, entry_lead_path};
use super::entry_stage::{band, p, stage};
use super::standins::{ReadLoad, RingGuide, ShapeReader, SideOrder, square_area, square_case};
use camcraft_pathkernel::entry::{EntryChoice, EntryKind, EntryPlanner, Hole, NO_SAFE_ENTRY};
use camcraft_pathkernel::guide::{Family, GuideChoice, GuidePlanner, GuideSet, RingRef, RingsChoice};
use camcraft_pathkernel::link::{Hop, LinkPolicy, LinkStage};
use camcraft_pathkernel::load::LoadControl;
use camcraft_pathkernel::order::{Direction, OrderChoice, OrderPlanner, OrderedSet, StartSide};
use camcraft_pathkernel::plan::Step;
use camcraft_pathkernel::{AxisControl, KernelRegion, MaterialSide, Recipe, Refusal, Region, Verdict, WorkPlane};

#[test]
fn leads_already_made_are_moves_of_the_level() {
    struct TwoAirCuts;
    impl GuidePlanner for TwoAirCuts {
        fn guide(&self, _r: &KernelRegion, _g: &GuideChoice, _tol: f64) -> Result<Verdict<GuideSet>, Refusal> {
            let c0 = curve(&[(10.0, -23.5), (15.0, -23.5)], false, 0, Family::Row);
            let c1 = curve(&[(5.0, -24.5), (15.0, -24.5)], false, 1, Family::Row);
            Ok(Verdict::done(GuideSet::new(vec![c0, c1])))
        }
    }
    struct KeepOrder;
    impl OrderPlanner for KeepOrder {
        fn order(&self, g: GuideSet, _r: &KernelRegion, _o: &OrderChoice, _s: Option<&Region>) -> Result<Verdict<OrderedSet>, Refusal> {
            let start = g.curves()[0].pts()[0].at();
            let curves = g.curves().to_vec();
            Ok(Verdict::done(OrderedSet::new(&g, curves, start, StartSide::Outside)?))
        }
    }
    fn band_region(_: MaterialSide) -> Result<KernelRegion, Refusal> {
        Ok(band(Region::empty()))
    }
    let hole = Hole::new(p(10.0, -25.5), 4.0).unwrap();
    let entry_choice = EntryChoice::new(EntryKind::Predrilled, 1.0, vec![hole]).unwrap();
    let guide_choice = GuideChoice::Rings(RingsChoice::new(RingRef::Boundary, 0.0, 1.0, None, None).unwrap());
    let recipe = Recipe::new(
        WorkPlane::setup_xy(0.0).unwrap(),
        AxisControl::Normal,
        guide_choice,
        LoadControl::None,
        OrderChoice { start: StartSide::Outside, direction: Direction::Climb },
        LinkPolicy::StayWhereProved,
        entry_choice,
    )
    .unwrap();
    let case = super::kit::Case {
        name: "entry-lead-made-in-level",
        material: MaterialSide::Outside,
        region: band_region,
        stock: square_area(p(10.0, 10.0), 60.0).unwrap(),
        recipe,
        reader: Box::new(ShapeReader(Region::empty())),
        no_split: false,
        recorded: None,
    };
    let planners = super::kit::Planners {
        guide: Box::new(TwoAirCuts),
        order: Box::new(KeepOrder),
        load: Box::new(ReadLoad { blind: true }),
        link: Box::new(LinkStage),
        entry: Box::new(stage()),
    };
    let run = super::kit::run(&planners, &case, StartSide::Outside).unwrap();
    let first_entry_lead = run
        .plan
        .steps()
        .iter()
        .find_map(|s| if let Step::Entry(e) = s { Some(entry_lead_path(e)) } else { None })
        .unwrap();
    assert!(first_entry_lead.len() >= 2, "the first entry has a lead in the plane");
    // No stay-down link in the plan may cross the entry lead already made.
    for s in run.plan.steps() {
        if let Step::Link(Hop::Stay(path)) = s {
            assert!(!cross(&path.points(), &first_entry_lead), "stay-down link crosses earlier entry lead: {:?}", path.points());
        }
    }
}

#[test]
fn kit_run_refuses_hole_lead_crossing_planned_ring_corners() {
    let mut case = square_case().unwrap();
    let hole = Hole::new(p(10.0, 10.0), 4.0).unwrap();
    let e = EntryChoice::new(EntryKind::Predrilled, 1.0, vec![hole]).unwrap();
    case.recipe = Recipe::new(
        *case.recipe.plane(),
        case.recipe.axis(),
        case.recipe.guide(),
        case.recipe.load(),
        case.recipe.order(),
        case.recipe.link(),
        e,
    )
    .unwrap();
    let planners = super::kit::Planners {
        guide: Box::new(RingGuide { extra: 0.0 }),
        order: Box::new(SideOrder),
        load: Box::new(ReadLoad { blind: false }),
        link: Box::new(LinkStage),
        entry: Box::new(stage()),
    };
    let err = super::kit::run(&planners, &case, StartSide::Outside).err().unwrap();
    assert_eq!(err.reason(), NO_SAFE_ENTRY);
}

#[test]
fn helix_flat_circle_crossing_its_own_ring_at_a_vertex_picks_clear_hand() {
    // 1.5 mm helix on `pocket_ring` (10..30): the CCW flat circle leaves its
    // own ring at (10, 13), a chord vertex on the ring edge (10, 30)->(10, 10).
    // The stage must reject the crossing hand and take the clear CW hand.
    let r = super::entry_stage::pocket(40.0, 40.0, false);
    let to = super::entry_stage::pocket_ring();
    let (e, _) = super::entry_level::done(
        stage()
            .entry_in_level(&to, &r, &Region::empty(), &choice(EntryKind::Helix), camcraft_pathkernel::link::Level::new(&[], std::slice::from_ref(&to)))
            .unwrap(),
    );
    assert_eq!(e.kind(), EntryKind::Helix);
    let pts = entry_lead_path(&e);
    assert!(pts.iter().all(|q| q.y <= 10.0 + 1e-6), "clear CW flat circle stays outside the ring: {pts:?}");
}

#[test]
fn exit_lead_out_rejects_a_link_passing_through_a_chord_end_vertex() {
    use camcraft_pathkernel::entry::{EntryPlanner, LEAD_OUT_CROSSES};
    use camcraft_pathkernel::link::Level;
    let r = band(Region::empty());
    let last = super::entry_stage::edge_ring();
    let free = stage().exit(&last, &r, &Region::empty()).unwrap();
    let free_pts = super::entry_level::lead_out_path(&free);
    let mid_idx = free_pts.len() / 2;
    let v = free_pts[mid_idx];
    let (a, b) = (free_pts[mid_idx - 1], free_pts[mid_idx + 1]);
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let len = dx.hypot(dy);
    let n = p(-dy / len, dx / len);
    // A stay link whose interior vertex sits on `v` (a chord end of the
    // lead-out) and crosses to the opposite side must be rejected.
    let link_vertex = vec![p(v.x - 2.0 * n.x, v.y - 2.0 * n.y), v, p(v.x + 2.0 * n.x, v.y + 2.0 * n.y)];
    let x = stage().exit_in_level(&last, &r, &Region::empty(), Level::new(std::slice::from_ref(&last), &[]).with_links(&[link_vertex])).unwrap();
    let x_pts = super::entry_level::lead_out_path(&x);
    assert!(x.lead_out().is_none() || x_pts != free_pts, "the lead-out passing through a link vertex is not kept");
    if x.lead_out().is_none() {
        assert_eq!(x.fallback().map(|f| f.reason()), Some(LEAD_OUT_CROSSES));
    }
    // A straight link passing directly through chord end `v` is also rejected.
    let link_straight = vec![p(v.x - 2.0 * n.x, v.y - 2.0 * n.y), p(v.x + 2.0 * n.x, v.y + 2.0 * n.y)];
    let x2 = stage().exit_in_level(&last, &r, &Region::empty(), Level::new(std::slice::from_ref(&last), &[]).with_links(&[link_straight])).unwrap();
    let x2_pts = super::entry_level::lead_out_path(&x2);
    assert!(x2.lead_out().is_none() || x2_pts != free_pts, "the lead-out with a chord end on a link is not kept");
}

#[test]
fn touches_at_ends_and_same_side_bounces_pass_while_vertex_pass_through_refuses() {
    use camcraft_pathkernel::entry::EntryPlanner;
    use camcraft_pathkernel::link::Level;
    let r = super::entry_stage::pocket(40.0, 40.0, false);
    let to = super::entry_stage::pocket_ring();
    let hole = Hole::new(p(20.0, 10.0), 4.0).unwrap();
    let holes = EntryChoice::new(EntryKind::Predrilled, 1.0, vec![hole]).unwrap();
    // Lead (20, 10) -> (10, 10) on its own ring, link ending on the lead,
    // and link bouncing off the lead on the same side all pass.
    let end_on_lead = vec![p(15.0, 14.0), p(15.0, 10.0)];
    let same_side = vec![p(15.0, 14.0), p(15.0, 10.0), p(16.0, 14.0)];
    for link in [end_on_lead, same_side] {
        let lvl = Level::new(&[], std::slice::from_ref(&to)).with_links(std::slice::from_ref(&link));
        assert!(stage().entry_in_level(&to, &r, &Region::empty(), &holes, lvl).is_ok(), "touch link {link:?} must pass");
    }
    // A link with its interior vertex on the lead crossing to the opposite side refuses.
    let through = vec![p(15.0, 14.0), p(15.0, 10.0), p(15.0, 6.0)];
    let err = stage()
        .entry_in_level(&to, &r, &Region::empty(), &holes, Level::new(&[], std::slice::from_ref(&to)).with_links(&[through]))
        .unwrap_err();
    assert_eq!(err.reason(), NO_SAFE_ENTRY);
}
