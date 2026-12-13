//! 直段可行域的点距离最小化。选择依据为原行程坐标，未达到的极限位置单独保留。

use super::{FeasibleNearest, FeasibleInterval, domain::Domain, nearest_to::PointObjective};
use super::{objective_check, super::{ClearanceParameter, entry}};
use crate::error::{cancel_at, capacity_error, observe_at, rejected};
use crate::region_boolean::WORKING_SET_LIMIT;
use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_memory::shared_query_control_cost;
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::segment_profile::{Exact, Projection, bracket};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

impl PointObjective for [Point;2] {
    type Minimum<'a> = FeasibleNearest<'a>;

    fn minimum<'a>(
        domain: Domain<'a>, h: Point, cancel: CancellationToken<'_>,
    ) -> Result<Option<Self::Minimum<'a>>> {
        query(domain,h,cancel)
    }
}

fn query<'a>(
    domain: Domain<'a>, h: Point, cancel: CancellationToken<'_>,
) -> Result<Option<FeasibleNearest<'a>>> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let bytes = domain.borrowed(cancel)?;
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let ledger = ResourceLedger::new(bytes,controls()?,WORKING_SET_LIMIT,WORKING_SET_LIMIT)?;
    publish(domain,h,&ledger,cancel,|| {})
}

fn controls() -> Result<u64> {
    let local = size_of::<(
        [Result<Option<FeasibleNearest<'_>>>; 10], [FeasibleInterval; 16],
        [ClearanceParameter; 32], [Projection; 8], [Domain<'_>; 12], [Point; 18],
        [i128; 48], [usize; 96], [Error; 24], [CancellationToken<'_>; 20],
    )>() as u64;
    let shared = shared_query_control_cost::<u64>()?.checked_mul(2).ok_or_else(capacity_error)?;
    entry::controls(local.checked_add(shared).ok_or_else(capacity_error)?)
}

fn publish<'a>(
    domain: Domain<'a>, h: Point, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    before_commit: impl FnOnce(),
) -> Result<Option<FeasibleNearest<'a>>> {
    let result = minimize(domain,h,ledger,cancel);
    ledger.seal()?;
    let verified = result?;
    before_commit();
    observe_at(cancel, ErrorStage::Commit)?;
    Ok(verified)
}

fn minimize<'a>(
    domain: Domain<'a>, h: Point, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Option<FeasibleNearest<'a>>> {
    if domain.len() == 0 { return Ok(None); }
    let path = domain.path();
    if path[0] == path[1] {
        let t = domain.get(0).ok_or_else(rejected)?.lower();
        return Ok(Some(FeasibleNearest::constant(domain,t,h)));
    }
    let mut words = BudgetedScratch::try_allocate_filled(ledger,Exact::objective_words()?,0u32,cancel)
        .map_err(cancel_at(ErrorStage::ResourceAdmission))?;
    let mut exact = Exact::new(words.as_mut_slice(),cancel);
    let stage = ErrorStage::CandidateConstruction;
    observe_at(cancel,stage)?;
    let candidate = bracket(path,h,domain.len(),|i,p| {
        observe_at(cancel,stage)?;
        exact.compare(domain.get(i).ok_or_else(rejected)?.lower().0,p)
    }).map_err(cancel_at(stage))?;
    let stage = ErrorStage::CandidateValidation;
    observe_at(cancel,stage)?;
    let verified = objective_check::select(domain,h,candidate,&mut exact).map_err(cancel_at(stage))?;
    Ok(Some(verified))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segment_profile::{
        ClearanceObstacle, ClearanceRule, ClearanceSupport, publish_segment_obstacle_map,
    };
    use core::ops::Bound::{Excluded,Unbounded};
    use cosmos_foundation::{CancellationState,ErrorCode};
    use cosmos_pointset_checker::RawPoint32;
    use cosmos_runtime::LedgerState;

    fn p(x: i32) -> Point { Point::try_from_i32(RawPoint32::new(x,0)).unwrap() }

    #[test]
    fn neighbor_exclusions_and_the_projection_must_follow_the_original_path() {
        let token = CancellationToken::empty();
        let path = [p(0),p(10)];
        let target = ClearanceObstacle { support:ClearanceSupport::Point(p(5)),threshold_nm:2 };
        let map = publish_segment_obstacle_map(path,&[target],token,0).unwrap();
        let set = map.feasible(&[ClearanceRule::AtLeast]).unwrap();
        let domain = Domain::Full(&set);
        let bytes = domain.borrowed(token).unwrap();
        let ledger = ResourceLedger::new(bytes,controls().unwrap(),WORKING_SET_LIMIT,WORKING_SET_LIMIT).unwrap();
        {
            let mut words = BudgetedScratch::try_allocate_filled(
                &ledger,Exact::objective_words().unwrap(),0u32,token,
            ).unwrap();
            let mut work = Exact::new(words.as_mut_slice(),token);
            let mut check = |n,q,cut| objective_check::select(domain,p(5),Projection { n,q,cut },&mut work);
            assert_eq!(check(50,100,1).unwrap().len(),2);
            for (n,q,cut) in [
                (0,100,1),(100,100,1),(49,100,1),(51,100,1),(5,10,1),
                (i128::MIN,100,1),(i128::MAX,i128::MAX,1),
                (50,100,0),(50,100,2),(50,100,usize::MAX),
            ] {
                assert_eq!(check(n,q,cut).err().unwrap().code,ErrorCode::CandidateRejected);
            }
        }
        ledger.seal().unwrap();
    }

    #[test]
    fn a_window_and_its_original_are_charged_and_cancelled_results_do_not_escape() {
        let map = publish_segment_obstacle_map([p(0),p(10)],&[],CancellationToken::empty(),0).unwrap();
        let set = map.feasible(&[]).unwrap();
        let view = set.within(Excluded(ClearanceParameter::from_ratio(1,4).unwrap()),Unbounded).unwrap();
        let state = CancellationState::new();
        let token = state.token();
        let domain = Domain::Window(&view);
        let bytes = domain.borrowed(token).unwrap();
        let base = Domain::Full(&set).borrowed(token).unwrap();
        assert_eq!(bytes,base+core::mem::size_of_val(&view) as u64);
        let fixed = controls().unwrap();
        let limit = bytes+fixed;
        let limited = ResourceLedger::new(bytes,fixed,limit,limit).unwrap();
        let err = publish(domain,p(5),&limited,token,|| panic!("不得提交")).err().unwrap();
        assert_eq!(err.code,ErrorCode::BudgetExceeded);
        let ledger = ResourceLedger::new(bytes,fixed,WORKING_SET_LIMIT,WORKING_SET_LIMIT).unwrap();
        let err = publish(domain,p(5),&ledger,token,|| {
            assert_eq!(ledger.snapshot().state,LedgerState::Sealed);
            state.request_cancel();
        }).err().unwrap();
        assert_eq!((err.code,err.stage),(ErrorCode::Cancelled,Some(ErrorStage::Commit)));
        for book in [limited.snapshot(),ledger.snapshot()] {
            assert_eq!(book.state,LedgerState::Sealed);
            assert_eq!((book.used,book.pending),(book.exit,0));
        }
    }
}
