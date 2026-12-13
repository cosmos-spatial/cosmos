//! 将给定行程范围与已核对的可行分量取交。不扫描或复制全部规则与分量。

use super::{FeasibleInterval, FeasibleParameters, FeasibleWindow, entry::invalid, window_check};
use super::super::{ClearanceEvent, map::{Coordinate, Path}};
use crate::error::{cancel_at, capacity_error, observe_at, rejected};
use crate::region_boolean::WORKING_SET_LIMIT;
use core::cmp::Ordering::{Equal, Greater};
use core::mem::{size_of, size_of_val};
use core::ops::{Bound::{self, Excluded, Included, Unbounded}, Range};
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_memory::shared_query_control_cost;
use cosmos_region_boundary::clearance_window;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

impl<S: Path> FeasibleParameters<'_, S> {
    /// 按行程次序限制两端。Unbounded 使用原行程首端或尾端，单项仍按原参数解释。
    pub fn within(
        &self, lower: Bound<S::Parameter>, upper: Bound<S::Parameter>,
    ) -> Result<FeasibleWindow<'_, S>> {
        self.within_with_cancel(lower, upper, CancellationToken::empty())
    }

    /// @brief 读取所有与指定行程范围相交的可行分量，保留孤立点及开闭界。
    /// @pre 显式坐标在实际行程内，按本路径解释。整周不自动环绕，反向范围报错。
    /// @post 同值且有开端得到空集。返回只读视图，错误或取消不交付部分区间。
    /// @complexity R 个原分量，O(log(R+1)) 次精确比较。固定控制和一次独占暂存。
    pub fn within_with_cancel(
        &self, lower: Bound<S::Parameter>, upper: Bound<S::Parameter>, cancel: CancellationToken<'_>,
    ) -> Result<FeasibleWindow<'_, S>> {
        observe_at(cancel, ErrorStage::InputValidation)?;
        let memory = borrowed(self, cancel)?;
        observe_at(cancel, ErrorStage::ResourceAdmission)?;
        let ledger = ResourceLedger::new(memory, controls::<S>()?, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
        publish(self, lower, upper, &ledger, cancel, || {})
    }
}

pub(super) fn borrowed<S: Path>(set: &FeasibleParameters<'_, S>, cancel: CancellationToken<'_>) -> Result<u64> {
    let extra = size_of_val(set).checked_add(size_of_val(set.map))
        .and_then(|n| n.checked_add(cancel.borrowed_state_bytes())).ok_or_else(capacity_error)?;
    set.map.cost().result_allocation_bytes.checked_add(set.runs.allocation_bytes())
        .and_then(|n| n.checked_add(extra as u64)).ok_or_else(capacity_error)
}

fn controls<S: Path>() -> Result<u64> {
    let local = size_of::<(
        [Result<FeasibleWindow<'_, S>>; 8], [Result<FeasibleInterval<S::Parameter>>; 16],
        [ClearanceEvent<'_, S::Parameter>; 8], [Bound<S::Parameter>; 12], [S::Parameter; 44],
        [Range<usize>; 8], [usize; 88], [Error; 20], [CancellationToken<'_>; 16],
    )>() as u64;
    let shared = shared_query_control_cost::<u64>()?.checked_mul(2).ok_or_else(capacity_error)?;
    S::Parameter::controls(local.checked_add(shared).ok_or_else(capacity_error)?)
}

fn publish<'a, S: Path>(
    set: &'a FeasibleParameters<'a, S>, lower: Bound<S::Parameter>, upper: Bound<S::Parameter>,
    ledger: &ResourceLedger, cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<FeasibleWindow<'a, S>> {
    let result = restrict(set, lower, upper, ledger, cancel);
    ledger.seal()?;
    let window = result?;
    before_commit();
    observe_at(cancel, ErrorStage::Commit)?;
    Ok(window)
}

fn resolve<P>(bound: Bound<P>, end: P) -> (P,bool) {
    match bound {
        Included(p) => (p,true),
        Excluded(p) => (p,false),
        Unbounded => (end,true),
    }
}

fn restrict<'a, S: Path>(
    set: &'a FeasibleParameters<'a, S>, lower: Bound<S::Parameter>, upper: Bound<S::Parameter>,
    ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<FeasibleWindow<'a, S>> {
    let mut words = BudgetedScratch::try_allocate_filled(ledger, S::Parameter::words()?, 0u32, cancel)
        .map_err(cancel_at(ErrorStage::ResourceAdmission))?;
    let mut cmp = |a: S::Parameter,b| a.compare_in(b, words.as_mut_slice(), cancel);
    let stage = ErrorStage::InputValidation;
    observe_at(cancel, stage)?;
    let start = set.map.get(0).ok_or_else(rejected)?.parameter();
    let last = set.map.len().checked_sub(1).ok_or_else(rejected)?;
    let end = set.map.get(last).ok_or_else(rejected)?.parameter();
    let (low,high) = (resolve(lower, start),resolve(upper, end));
    // 结合顺序，只需比较 start≤low≤high≤end。即使可行集为空也不能省略。
    let order = cmp(low.0, high.0).map_err(cancel_at(stage))?;
    if order == Greater || cmp(start, low.0).map_err(cancel_at(stage))? == Greater
        || cmp(high.0, end).map_err(cancel_at(stage))? == Greater {
        return Err(invalid());
    }
    if order == Equal && !(low.1 && high.1) { return Ok(FeasibleWindow::empty(set)); }
    let stage = ErrorStage::CandidateConstruction;
    observe_at(cancel, stage)?;
    let indices = clearance_window::range(set.len(), low, high, |i| {
        let run = set.get(i).ok_or_else(rejected)?;
        Ok([(run.lower(),run.includes_lower()), (run.upper(),run.includes_upper())])
    }, &mut cmp, cancel).map_err(cancel_at(stage))?;
    let stage = ErrorStage::CandidateValidation;
    observe_at(cancel, stage)?;
    window_check::verify(set, indices, low, high, cmp).map_err(cancel_at(stage))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segment_profile::{
        ClearanceMap, ClearanceObstacle, ClearanceParameter, ClearanceRule, ClearanceSupport,
        publish_segment_obstacle_map,
    };
    use cosmos_foundation::{CancellationState, ErrorCode};
    use cosmos_pointset_checker::{Point, RawPoint32};
    use cosmos_runtime::LedgerState;

    fn path() -> ClearanceMap {
        let p = |x| Point::try_from_i32(RawPoint32::new(x,0)).unwrap();
        let hole = ClearanceObstacle { support: ClearanceSupport::Point(p(2)), threshold_nm: 0 };
        publish_segment_obstacle_map([p(0),p(4)], &[hole], CancellationToken::empty(), 0).unwrap()
    }

    #[test]
    fn an_empty_result_must_prove_both_exclusions_including_a_shared_open_cut() {
        let map = path();
        let set = map.feasible(&[ClearanceRule::StrictlyGreater]).unwrap();
        let token = CancellationToken::empty();
        let bytes = borrowed(&set, token).unwrap();
        let ledger = ResourceLedger::new(bytes, controls::<[Point;2]>().unwrap(), WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
        let q = |n| (ClearanceParameter::from_ratio(n,4).unwrap(), true);
        crate::segment_profile::entry::with_workspace(&ledger, token, |exact| {
            let mut check = |range, low, high| window_check::verify(&set, range, q(low), q(high),
                |a,b| exact.compare(a.0,b.0));
            assert_eq!(check(0..2,1,3).unwrap().len(), 2);
            assert!(check(1..1,2,2).unwrap().is_empty());
            for (range, left, right) in [
                (1..1,1,3), (0..1,1,3), (1..2,1,3), (0..2,2,2),
                (0..0,2,2), (2..2,2,2), (0..3,1,3), (Range {start: 2,end: 1},1,3),
            ] {
                assert_eq!(check(range,left,right).err().unwrap().code, ErrorCode::CandidateRejected);
            }
            Ok(())
        }).unwrap();
        ledger.seal().unwrap();
    }

    #[test]
    fn the_view_accounts_for_both_borrows_and_exits_after_scratch_release() {
        let map = path();
        let set = map.feasible(&[ClearanceRule::StrictlyGreater]).unwrap();
        let state = CancellationState::new();
        let token = state.token();
        let bytes = borrowed(&set, token).unwrap();
        let expected = map.cost().result_allocation_bytes + set.runs.allocation_bytes()
            + (size_of_val(&set) + size_of_val(&map) + token.borrowed_state_bytes()) as u64;
        assert_eq!(bytes, expected);
        let fixed = controls::<[Point;2]>().unwrap();
        let limit = bytes + fixed;
        let limited = ResourceLedger::new(bytes, fixed, limit, limit).unwrap();
        let err = publish(&set, Unbounded, Unbounded, &limited, token, || panic!("不得提交")).err().unwrap();
        assert_eq!(err.code, ErrorCode::BudgetExceeded);
        let ledger = ResourceLedger::new(bytes, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
        let err = publish(&set, Unbounded, Unbounded, &ledger, token, || {
            assert_eq!(ledger.snapshot().state, LedgerState::Sealed);
            state.request_cancel();
        }).err().unwrap();
        assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
        for book in [ledger.snapshot(), limited.snapshot()] {
            assert_eq!(book.state, LedgerState::Sealed);
            assert_eq!((book.used, book.pending), (book.exit, 0));
        }
    }
}
