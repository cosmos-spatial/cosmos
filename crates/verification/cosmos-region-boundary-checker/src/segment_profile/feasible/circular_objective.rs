//! 普通弧和完整一周可行域上的点距离最小化。两类行程共用参数搜索与独立核验。

use super::{nearest_to::PointObjective, ArcFeasibleInterval, domain::Domain, minimum::PointMinimum};
use super::{circular_limit::{self, Objective}, circular_order};
use super::super::{circular_nearest::directions::{Frame, compare, delta}, map::{Path, feet}};
use crate::arc_profile::{self, ArcClearanceParameter as Time};
use crate::error::{cancel_at, capacity_error, observe_at, rejected};
use crate::region_boolean::WORKING_SET_LIMIT;
use core::{cmp::Ordering::Less, mem::size_of};
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_memory::shared_query_control_cost;
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::{arc_profile::{CircleTraversal, CircularSource, Exact}, clearance_window};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use cosmos_support_checker::DirectedFragment;

/// 仅将已验可行域的原源值还原成同一有向圆行程。外部不能另传路径。
pub trait Circular: Path<Parameter=Time> {
    fn circular(self) -> CircularSource;
}

impl Circular for DirectedFragment {
    fn circular(self) -> CircularSource { CircularSource::Arc(self) }
}

impl Circular for CircleTraversal {
    fn circular(self) -> CircularSource { CircularSource::Traversal(self) }
}

impl<S: Circular + 'static> PointObjective for S {
    type Minimum<'a> = PointMinimum<'a,S,3>;

    fn minimum<'a>(
        domain: Domain<'a,S>, h: Point, cancel: CancellationToken<'_>,
    ) -> Result<Option<Self::Minimum<'a>>> {
        query(domain,h,cancel)
    }
}

fn query<'a,S: Circular>(
    domain: Domain<'a,S>, h: Point, cancel: CancellationToken<'_>,
) -> Result<Option<PointMinimum<'a,S,3>>> {
    observe_at(cancel,ErrorStage::InputValidation)?;
    let bytes = domain.borrowed(cancel)?;
    observe_at(cancel,ErrorStage::ResourceAdmission)?;
    let ledger = ResourceLedger::new(bytes,controls::<S>()?,WORKING_SET_LIMIT,WORKING_SET_LIMIT)?;
    publish(domain,h,&ledger,cancel,|| {})
}

fn controls<S: Circular>() -> Result<u64> {
    let local = size_of::<(
        [Result<Option<PointMinimum<'_,S,3>>>; 10], [ArcFeasibleInterval; 16],
        [Option<(Time,bool)>; 32], [Time; 48], [Objective; 10], [Domain<'_,S>; 12],
        [CircularSource; 12], [Point; 24], [i128; 72], [usize; 112],
        [Error; 24], [CancellationToken<'_>; 20],
    )>() as u64;
    let shared = shared_query_control_cost::<u64>()?.checked_mul(2).ok_or_else(capacity_error)?;
    let total = local.checked_add(shared).and_then(|n| n.checked_add(feet::controls()))
        .ok_or_else(capacity_error)?;
    arc_profile::controls(total)
}

fn publish<'a,S: Circular>(
    domain: Domain<'a,S>, h: Point, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    before_commit: impl FnOnce(),
) -> Result<Option<PointMinimum<'a,S,3>>> {
    let result = solve(domain,h,ledger,cancel);
    ledger.seal()?;
    let verified = result?;
    before_commit();
    observe_at(cancel,ErrorStage::Commit)?;
    Ok(verified)
}

fn solve<'a,S: Circular>(
    domain: Domain<'a,S>, h: Point, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Option<PointMinimum<'a,S,3>>> {
    if domain.len() == 0 { return Ok(None); }
    let path = domain.path().circular();
    let frame = Frame::new(path)?;
    let v = delta([h.x(),h.y()],frame.center);
    if v == [0,0] { return PointMinimum::centered(domain,h).map(Some); }
    let mut words = BudgetedScratch::try_allocate_filled(ledger,Exact::objective_words()?,0u32,cancel)
        .map_err(cancel_at(ErrorStage::ResourceAdmission))?;
    let ray = frame.time(v);
    let check = ErrorStage::CandidateValidation;
    observe_at(cancel,check)?;
    circular_order::verify_ray(path,frame,h,v,ray,words.as_mut_slice(),cancel)
        .map_err(cancel_at(check))?;
    let stage = ErrorStage::CandidateConstruction;
    observe_at(cancel,stage)?;
    let mut work = Exact::new(words.as_mut_slice(),cancel);
    let cut = clearance_window::partition(domain.len(),|i| {
        let run = domain.get(i).ok_or_else(rejected)?;
        Ok(compare(run.lower(),ray,&mut work)? != Less)
    },cancel).map_err(cancel_at(stage))?;
    observe_at(cancel,check)?;
    let objective = Objective { frame,h,v,ray };
    circular_limit::select(domain,objective,cut,&mut work).map(Some).map_err(cancel_at(check))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segment_profile::publish_circle_obstacle_map;
    use core::ops::Bound::{Included,Unbounded};
    use cosmos_foundation::{CancellationState, ErrorCode};
    use cosmos_intersection::ArcDirection::Counterclockwise;
    use cosmos_pointset_checker::RawPoint32;
    use cosmos_region_boundary::arc_profile::Root;
    use cosmos_runtime::LedgerState;

    fn p(x: i32, y: i32) -> Point { Point::try_from_i32(RawPoint32::new(x,y)).unwrap() }

    fn lap() -> CircleTraversal {
        CircleTraversal { center:p(0,0), start:p(5,0), direction:Counterclockwise }
    }

    #[test]
    fn a_forged_seam_wrong_ray_or_false_cut_is_rejected() {
        let token = CancellationToken::empty();
        let map = publish_circle_obstacle_map(lap(),&[],token,0).unwrap();
        let set = map.feasible(&[]).unwrap();
        let domain = Domain::Full(&set);
        let path = domain.path().circular();
        let frame = Frame::new(path).unwrap();
        let h = p(0,5);
        let v = [0,5];
        let ray = frame.time(v);
        let obj = Objective { frame,h,v,ray };
        let fixed = controls::<CircleTraversal>().unwrap();
        let bytes = domain.borrowed(token).unwrap();
        let ledger = ResourceLedger::new(bytes,fixed,WORKING_SET_LIMIT,WORKING_SET_LIMIT).unwrap();
        {
            let mut words = BudgetedScratch::try_allocate_filled(
                &ledger,Exact::objective_words().unwrap(),0u32,token,
            ).unwrap();
            let mut check = |t| circular_order::verify_ray(path,frame,h,v,t,words.as_mut_slice(),token);
            check(ray).unwrap();
            for (chart,n,d) in [(0,1,2),(0,0,1),(1,0,1),(2,1,1),(3,1,1),(4,0,1),(0,2,1)] {
                let t = Time { chart,root:Root::ratio(n,d) };
                assert_eq!(check(t).unwrap_err().code,ErrorCode::CandidateRejected);
            }
            let mut work = Exact::new(words.as_mut_slice(),token);
            let mut evaluate = |cut| circular_limit::select(domain,obj,cut,&mut work);
            assert_eq!(evaluate(1).unwrap().len(),1);
            for cut in [0,2,usize::MAX] {
                assert_eq!(evaluate(cut).err().unwrap().code,ErrorCode::CandidateRejected);
            }
        }
        ledger.seal().unwrap();
    }

    #[test]
    fn window_borrows_and_the_objective_workspace_are_charged_before_publication() {
        let map = publish_circle_obstacle_map(lap(),&[],CancellationToken::empty(),0).unwrap();
        let set = map.feasible(&[]).unwrap();
        let start = Time::from_chart_ratio(0,1,3).unwrap();
        let view = set.within(Included(start),Unbounded).unwrap();
        let domain = Domain::Window(&view);
        let state = CancellationState::new();
        let token = state.token();
        let bytes = domain.borrowed(token).unwrap();
        let base = Domain::Full(&set).borrowed(token).unwrap();
        assert_eq!(bytes,base+core::mem::size_of_val(&view) as u64);
        let fixed = controls::<CircleTraversal>().unwrap();
        let limit = bytes+fixed;
        let limited = ResourceLedger::new(bytes,fixed,limit,limit).unwrap();
        let err = publish(domain,p(5,1),&limited,token,|| panic!("不得提交")).err().unwrap();
        assert_eq!(err.code,ErrorCode::BudgetExceeded);
        let ledger = ResourceLedger::new(bytes,fixed,WORKING_SET_LIMIT,WORKING_SET_LIMIT).unwrap();
        let err = publish(domain,p(5,1),&ledger,token,|| {
            assert_eq!(ledger.snapshot().state,LedgerState::Sealed);
            state.request_cancel();
        }).err().unwrap();
        assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
        assert!(ledger.snapshot().high_water >= limit+4*Exact::objective_words().unwrap() as u64);
        for book in [limited.snapshot(),ledger.snapshot()] {
            assert_eq!(book.state,LedgerState::Sealed);
            assert_eq!((book.used,book.pending),(book.exit,0));
        }
    }
}
