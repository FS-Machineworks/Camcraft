//! A trace through all the stages of the kernel (#4236): the chain region
//! of a trace (#4176) goes through the real guide, order, load, link and
//! entry stages, and the law kit reads L1 to L7 and the link rule on it.
//! The entry of a trace is in air above the material top, a ramp along
//! its own curve or a plunge: the chain region has no area beside the
//! curve, so no lead in the plane is proved.
//!
//! L7 reads a record made by hand from the picked chains (a trace at
//! offset 0 is its chain), not from a kernel run.
//! Provenance: our own design record (RECOMMENDED.md "#4024 - Path kernel
//! K0", "Stage 6: Entry and exit") and
//! docs/decisions/4176-kernel-guides-medial-trace-helix.md decision 4.

use camcraft_pathkernel::entry::{ArcChoice, EntryChoice, EntryKind, EntryStage, Heights, MaterialChoice};
use camcraft_pathkernel::guide::{Curve, Family, GuideChoice, TraceOffset, TracePlanner};
use camcraft_pathkernel::link::{LinkPolicy, LinkStage};
use camcraft_pathkernel::load::{LoadControl, LoadStage};
use camcraft_pathkernel::order::{OrderChoice, OrderStage, StartSide};
use camcraft_pathkernel::plan::Step;
use camcraft_pathkernel::{
    AxisControl, Chain, KernelRegion, Loop, MaterialSide, PlanePoint, Point2, Recipe, Refusal, Region, Selection, ToolShape, WorkPlane, chain_region,
};

use super::guide_kit::{p, rect};
use super::kit::{Case, Planners, run};
use super::registry::{KindRecipe, check_all, law_failures};
use super::standins::ShapeReader;

/// The open chain (0, 0) - (20, 0) - (20, 10).
fn ell() -> Vec<Point2> {
    vec![p(0.0, 0.0), p(20.0, 0.0), p(20.0, 10.0)]
}

/// The closed square of side 10 at (30, 0), counter-clockwise.
fn square() -> Vec<Point2> {
    rect(30.0, 0.0, 40.0, 10.0)
}

fn region_of(chains: Vec<Chain>) -> Result<KernelRegion, Refusal> {
    let tool = ToolShape::disc(1.0, 0.0, true, 10.0)?;
    let sel = Selection::new(chains).map_err(|_| Refusal::new(camcraft_pathkernel::Stage::Region, "the trace fixture failed"))?;
    chain_region(&sel, WorkPlane::setup_xy(0.0)?, tool, Region::empty())
}

fn open_trace(_m: MaterialSide) -> Result<KernelRegion, Refusal> {
    region_of(vec![Chain::open(ell())?])
}

fn closed_trace(_m: MaterialSide) -> Result<KernelRegion, Refusal> {
    region_of(vec![Chain::closed(square())?])
}

/// The five stages of the kernel, with the material top 2 mm above the
/// cut and a load limit of the default (ae/D 0.5).
fn planners() -> Result<Planners, Refusal> {
    let entry = EntryStage::new(Heights::new(2.0, 1.0, 10.0)?, ArcChoice::new(2.0, 90.0)?, 0.01)?;
    Ok(Planners {
        guide: Box::new(TracePlanner),
        order: Box::new(OrderStage),
        load: Box::new(LoadStage::default()),
        link: Box::new(LinkStage),
        entry: Box::new(entry),
    })
}

fn recipe(kind: EntryKind) -> Result<Recipe, Refusal> {
    let guide = GuideChoice::Trace(TraceOffset::new(0.0)?);
    let entry = EntryChoice::new(kind, 2.0, vec![])?.with_material(MaterialChoice::new(5.0, Some(1.0))?);
    Recipe::new(WorkPlane::setup_xy(0.0)?, AxisControl::Normal, guide, LoadControl::None, OrderChoice::default(), LinkPolicy::StayWhereProved, entry)
}

/// The record of a trace at offset 0: the chain itself, at the depth 0.
fn record(pts: Vec<Point2>, closed: bool) -> Result<Vec<Curve>, Refusal> {
    let pts = pts.into_iter().map(|q| PlanePoint::new(q, 0.0)).collect::<Result<Vec<_>, _>>()?;
    Ok(vec![Curve::new(pts, None, closed, 0, Family::Trace)?])
}

fn case(name: &'static str, region: fn(MaterialSide) -> Result<KernelRegion, Refusal>, kind: EntryKind, rec: Vec<Curve>) -> Result<Case, Refusal> {
    let stock = Region::new(vec![Loop::new(rect(-5.0, -5.0, 45.0, 15.0)).map_err(|_| Refusal::new(camcraft_pathkernel::Stage::Region, "the stock fixture failed"))?])
        .map_err(|_| Refusal::new(camcraft_pathkernel::Stage::Region, "the stock fixture failed"))?;
    let reader = Box::new(ShapeReader(stock.clone()));
    Ok(Case { name, region, material: MaterialSide::Inside, recipe: recipe(kind)?, stock, reader, no_split: false, recorded: Some(rec) })
}

/// The trace as one kind: an open chain with a ramp entry, a closed chain
/// with a plunge entry.
fn trace_kind() -> Result<KindRecipe, Refusal> {
    let cases = vec![
        case("trace, open chain, ramp", open_trace, EntryKind::Ramp, record(ell(), false)?)?,
        case("trace, closed chain, plunge", closed_trace, EntryKind::Plunge, record(square(), true)?)?,
    ];
    Ok(KindRecipe { planners: planners()?, cases, refusals: vec![] })
}

#[test]
fn a_trace_runs_through_every_stage_and_obeys_every_law() {
    let kr = trace_kind().unwrap();
    let f = law_failures("trace", &kr);
    assert!(f.is_empty(), "{}", f.join("\n"));
    for c in &kr.cases {
        let v = check_all(&kr.planners, c);
        assert_eq!(v.len(), 8, "{}: L1 to L7 and the link rule", c.name);
        assert!(v.iter().all(|x| x.held()), "{}: {v:?}", c.name);
    }
}

#[test]
fn a_trace_enters_by_the_asked_ramp_or_plunge_and_exits_with_no_lead_out() {
    let kr = trace_kind().unwrap();
    for (c, kind) in kr.cases.iter().zip([EntryKind::Ramp, EntryKind::Plunge]) {
        let r = run(&kr.planners, c, StartSide::Auto).unwrap();
        let entries: Vec<_> = r.plan.steps().iter().filter_map(|s| if let Step::Entry(e) = s { Some(e) } else { None }).collect();
        assert_eq!(entries.len(), 1, "{}: one entry", c.name);
        assert_eq!(entries[0].kind(), kind, "{}", c.name);
        assert!(r.entries.iter().all(|v| v.postable()), "{}: {:?}", c.name, r.entries);
        let Some(Step::Exit(x)) = r.plan.steps().last() else { panic!("{}: the plan ends with an exit", c.name) };
        assert!(x.lead_out().is_none(), "{}: a trace has no proved room beside its curve", c.name);
    }
}

#[test]
fn an_asked_helix_on_a_trace_falls_back_to_a_named_ramp() {
    let kr = trace_kind().unwrap();
    let mut c = case("trace, open chain, helix", open_trace, EntryKind::Helix, record(ell(), false).unwrap()).unwrap();
    c.recipe = recipe(EntryKind::Helix).unwrap();
    let r = run(&kr.planners, &c, StartSide::Auto).unwrap();
    let v = &r.entries[0];
    assert_eq!(v.out().map(|e| e.kind()), Some(EntryKind::Ramp), "{v:?}");
    let camcraft_pathkernel::Verdict::Done { fallbacks, .. } = v else { panic!("a done verdict: {v:?}") };
    assert_eq!(fallbacks.len(), 1, "the fallback from the helix is named: {v:?}");
    assert!(check_all(&kr.planners, &c).iter().all(|x| x.held()));
}
