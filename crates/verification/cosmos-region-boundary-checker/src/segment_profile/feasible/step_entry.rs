//! 直段完整可行集及其窗口的等分步号。全部分量共用一个受控账目和一份实根工作区。

use super::{FeasibleInterval, FeasibleParameters, FeasibleSteps, FeasibleWindow, entry::invalid};
use super::{domain::Domain, step_check, steps, window, super::entry};
use crate::error::{cancel_at, capacity_error, observe_at, require};
use crate::region_boolean::WORKING_SET_LIMIT;
use core::{mem::{size_of, size_of_val}, ops::RangeInclusive};
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_memory::{BufferLayout, Building, Frozen, LoanBuffer, shared_query_control_cost};
use cosmos_region_boundary::segment_profile::merge_steps;
use cosmos_runtime::{
    BudgetedBuffer, BudgetedScratch, PreparedResult, ResourceLedger, resource_entry_control_cost,
    shared_result_control_cost,
};

impl FeasibleParameters<'_> {
    /// 在整条原直段上求所有可行编号 k，参数为 k/q，包括首尾。
    pub fn step_ranges(&self, q: u32) -> Result<FeasibleSteps> {
        self.step_ranges_with_cancel(q, CancellationToken::empty())
    }

    /// @brief 将每个连续分量与整段等分域求交，按整数相邻关系给出最大连续步号段。
    /// @pre q>0。原参数保持不变，静止路径也保留每个参数。
    /// @post 结果自持。无可行编号返回空表，失败或取消没有部分结果。
    /// @complexity R 个分量，O(R log(q+1)) 时间和 O(R) 存储，不展开 q 个位置。
    pub fn step_ranges_with_cancel(&self, q: u32, cancel: CancellationToken<'_>) -> Result<FeasibleSteps> {
        let ledger = budget(self, 0, q, cancel)?;
        publish(Domain::Full(self), q, &ledger, cancel, || {})
    }
}

impl FeasibleWindow<'_> {
    /// 只求窗口内全部可行编号。分母 q 仍对应整条原直段。
    pub fn step_ranges(&self, q: u32) -> Result<FeasibleSteps> {
        self.step_ranges_with_cancel(q, CancellationToken::empty())
    }

    /// @brief 在已核验的窗口首尾及内部各分量上筛选相同等分域。
    /// @pre q>0。窗口及其原集在同步调用期间只读。
    /// @post 返回的原步号段可以脱离窗口使用。失败或提交前取消无部分结果。
    /// @complexity R 个窗口内分量，O(R log(q+1)) 时间、O(R) 空间。
    pub fn step_ranges_with_cancel(&self, q: u32, cancel: CancellationToken<'_>) -> Result<FeasibleSteps> {
        let ledger = budget(self.original, size_of_val(self), q, cancel)?;
        publish(Domain::Window(self), q, &ledger, cancel, || {})
    }
}

fn budget(
    set: &FeasibleParameters<'_>, view: usize, q: u32, cancel: CancellationToken<'_>,
) -> Result<ResourceLedger> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    if q == 0 { return Err(invalid()); }
    let borrowed = window::borrowed(set, cancel)?.checked_add(view as u64).ok_or_else(capacity_error)?;
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let local = size_of::<(
        [Result<FeasibleSteps>; 8], [FeasibleInterval; 16], [FeasibleWindow<'_>; 5], [Domain<'_>; 6],
        [[cosmos_pointset_checker::Point;2]; 4],
        [Result<Option<RangeInclusive<u32>>>; 8], [Result<BudgetedScratch<'_, [u32; 2]>>; 4],
        [BufferLayout<u64>; 5], [LoanBuffer<'_, u64>; 4], [Result<BudgetedBuffer<'_, u64, Building>>; 4],
        [Result<BudgetedBuffer<'_, u64, Frozen>>; 5], [Result<PreparedResult<'_, u64>>; 6],
        [usize; 128], [u64; 96], [Error; 24], [CancellationToken<'_>; 24],
    )>() as u64;
    let outer = [local, shared_query_control_cost::<u64>()?, shared_query_control_cost::<u64>()?,
        resource_entry_control_cost::<u64>()?,
        shared_result_control_cost::<u64>()?].into_iter()
        .try_fold(0, |sum, bytes| u64::checked_add(sum,bytes).ok_or_else(capacity_error))?;
    ResourceLedger::new(borrowed, entry::controls(outer)?, WORKING_SET_LIMIT, WORKING_SET_LIMIT)
}

fn publish(
    domain: Domain<'_>, q: u32, ledger: &ResourceLedger,
    cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<FeasibleSteps> {
    // 路径与分量均从同一只读域解码，窗口不改变原路径。
    let items = (0..domain.len()).map(|i| domain.get(i).expect("原分量范围已核对"));
    let path = domain.path();
    let result = prepare(items, q, ledger, cancel).and_then(|(count, prepared)| {
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        let words = prepared.finish_for_return().map_err(|(error, _)| error)?;
        Ok(FeasibleSteps { path, q, count, words })
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l>(
    items: impl ExactSizeIterator<Item=FeasibleInterval>, q: u32, ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<(u64, PreparedResult<'l, u64>)> {
    let size = items.len();
    let mut pieces = BudgetedScratch::try_allocate(ledger, size)?;
    if size != 0 {
        entry::with_workspace(ledger, cancel, |work| {
            let mut visited = 0;
            for interval in items {
                if let Some(range) = steps::verified(interval, q, work, cancel)? {
                    pieces.push([*range.start(), *range.end()])?;
                }
                visited += 1;
            }
            require(visited == size)
        })?;
    }
    let frozen = merge_steps(pieces.as_slice(), ledger, cancel)
        .map_err(cancel_at(ErrorStage::CandidateConstruction))?;
    let count = step_check::verify(pieces.as_slice(), frozen.as_slice(), q, cancel)?;
    drop(pieces);
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let ready = frozen.try_prepare_shared().map_err(|(error, _)| error)?;
    Ok((count, ready))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segment_profile::{ClearanceParameter, publish_segment_obstacle_map};
    use core::ops::Bound::{Excluded, Unbounded};
    use cosmos_foundation::{CancellationState, ErrorCode};
    use cosmos_pointset_checker::{Point, RawPoint32};
    use cosmos_runtime::LedgerState;

    #[test]
    fn window_borrow_and_a_pending_return_are_charged_until_exit() {
        let p = Point::try_from_i32(RawPoint32::new(0,0)).unwrap();
        let map = publish_segment_obstacle_map([p;2], &[], CancellationToken::empty(), 0).unwrap();
        let set = map.feasible(&[]).unwrap();
        let left = Excluded(ClearanceParameter::from_ratio(1,4).unwrap());
        let window = set.within(left,Unbounded).unwrap();
        let state = CancellationState::new();
        let token = state.token();
        let ledger = budget(&set, size_of_val(&window), 8, token).unwrap();
        let snap = ledger.snapshot();
        assert_eq!(snap.borrowed, window::borrowed(&set,token).unwrap()+size_of_val(&window) as u64);
        let limit = snap.borrowed + snap.exit + 1024;
        let limited = ResourceLedger::new(snap.borrowed,snap.exit,limit,limit).unwrap();
        let err = publish(Domain::Window(&window),8,&limited,token,|| panic!("不得提交")).err().unwrap();
        assert_eq!(err.code, ErrorCode::BudgetExceeded);
        assert!(limited.snapshot().high_water > snap.borrowed+snap.exit);
        let err = publish(Domain::Window(&window),8,&ledger,token,|| state.request_cancel()).err().unwrap();
        assert_eq!((err.code,err.stage),(ErrorCode::Cancelled, Some(ErrorStage::Commit)));
        for book in [limited.snapshot(),ledger.snapshot()] {
            assert_eq!(book.state,LedgerState::Sealed);
            assert_eq!((book.used,book.pending),(book.exit,0));
        }
    }
}
