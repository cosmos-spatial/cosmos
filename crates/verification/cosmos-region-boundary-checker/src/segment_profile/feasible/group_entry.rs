use super::{ClearanceCondition, FeasibleParameters, entry, group_check};
use super::super::{ClearanceMap, map::Path};
use crate::error::{cancel_at, capacity_error, observe_at};
use crate::region_boolean::WORKING_SET_LIMIT;
use core::mem::{size_of, size_of_val};
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_region_boundary::segment_profile::{build_grouped, grouped_controls};
use cosmos_runtime::{BudgetedScratch, PreparedResult, ResourceLedger};

impl<S: Path> ClearanceMap<S> {
    /// 对每个非空目标组取最小裕量，再求所有组在同一行程位置满足各自条件的完整区间。
    pub fn feasible_by_group(
        &self, membership: &[u32], conditions: &[ClearanceCondition],
    ) -> Result<FeasibleParameters<'_, S>> {
        self.feasible_by_group_with_cancel(membership, conditions, CancellationToken::empty())
    }

    /// @brief 条件比较组内 min(dᵢ−sᵢ) 与零。不同组的条件须同时成立。
    /// @pre membership 按原目标顺序给出 conditions 的下标。每组非空，允许成员不连续。
    /// 当组内使用共同阈值且片段并集为父目标完整支撑时，才据此解释父目标的阈值关系。
    /// @post 返回借用本图的极大可行区间，保留开闭和孤立点，不借用输入表。
    /// 空图和空表给出闭全程。归属、容量、资源、核验错误或取消均不交付部分结果。
    /// @complexity N 个目标、P 组、H 个位置、K 次变动。O(N+P+H+K) 时间与工作集。
    /// @thread_safety 每次调用独占暂存，并发只读。提交前复查取消。
    pub fn feasible_by_group_with_cancel(
        &self, membership: &[u32], conditions: &[ClearanceCondition], cancel: CancellationToken<'_>,
    ) -> Result<FeasibleParameters<'_, S>> {
        observe_at(cancel, ErrorStage::InputValidation)?;
        if membership.len() != self.target_count() as usize || conditions.len() > membership.len() {
            return Err(entry::invalid());
        }
        observe_at(cancel, ErrorStage::ResourceAdmission)?;
        let borrowed = borrowed_bytes(self, membership, conditions, cancel)?;
        let ledger = ResourceLedger::new(borrowed, controls::<S>()?, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
        publish(self, membership, conditions, &ledger, cancel, || {})
    }
}

fn publish<'m, S: Path>(
    map: &'m ClearanceMap<S>, membership: &[u32], conditions: &[ClearanceCondition],
    ledger: &ResourceLedger, cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<FeasibleParameters<'m, S>> {
    let candidate = prepare(map, membership, conditions, ledger, cancel);
    entry::finish(map, candidate, ledger, cancel, before_commit)
}

fn prepare<'l, S: Path>(
    map: &ClearanceMap<S>, membership: &[u32], conditions: &[ClearanceCondition],
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<PreparedResult<'l, u64>> {
    validate(membership, conditions.len(), ledger, cancel)?;
    let cells = map.len().checked_mul(2).and_then(|n| n.checked_sub(1)).ok_or_else(capacity_error)?;
    let events = map.iter().map(|event| {
        let changes = event.changes().map(|row| (row.index, row.at, row.after));
        (event.after().is_some(), changes)
    });
    let frozen = build_grouped(events, membership, conditions, cells, ledger, cancel)
        .map_err(cancel_at(ErrorStage::CandidateConstruction))?;
    group_check::frozen(map, membership, conditions, frozen.as_slice(), ledger, cancel)?;
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    frozen.try_prepare_shared().map_err(|(error, _)| error)
}

fn validate(
    membership: &[u32], groups: usize, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<()> {
    let stage = ErrorStage::InputValidation;
    let mut seen = BudgetedScratch::try_allocate_filled(ledger, groups, 0u8, cancel)
        .map_err(cancel_at(stage))?;
    let mut remaining = groups;
    for (i, &group) in membership.iter().enumerate() {
        observe_at(cancel, stage)?;
        let slot = seen.as_mut_slice().get_mut(group as usize)
            .ok_or_else(|| Error { input_index: Some(i as u64), ..entry::invalid() })?;
        if *slot == 0 {
            *slot = 1;
            remaining -= 1;
        }
    }
    if remaining != 0 { return Err(entry::invalid()); }
    Ok(())
}

fn borrowed_bytes<S: Path>(
    map: &ClearanceMap<S>, membership: &[u32], conditions: &[ClearanceCondition],
    cancel: CancellationToken<'_>,
) -> Result<u64> {
    [size_of_val(map), size_of_val(membership), size_of_val(conditions), cancel.borrowed_state_bytes()]
        .into_iter().try_fold(map.cost().result_allocation_bytes, |sum, bytes| {
            sum.checked_add(bytes as u64).ok_or_else(capacity_error)
        })
}

fn controls<S: Path>() -> Result<u64> {
    let extra = size_of::<(
        [Result<BudgetedScratch<'_, group_check::Reach>>; 4], [group_check::Reach; 12],
        [Result<BudgetedScratch<'_, u64>>; 6], [Result<PreparedResult<'_, u64>>; 3],
        [&[u32]; 16], [&[ClearanceCondition]; 16], [ClearanceCondition; 16],
        [usize; 128], [u64; 64], [Error; 16], [CancellationToken<'_>; 12],
    )>() as u64;
    entry::controls::<S>()?.checked_add(grouped_controls()).and_then(|n| n.checked_add(extra))
        .ok_or_else(capacity_error)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segment_profile::{ClearanceTarget, publish_segment_clearance_map};
    use cosmos_foundation::{CancellationState, ErrorCode};
    use cosmos_pointset_checker::{Point, RawPoint32};
    use cosmos_runtime::LedgerState;
    use cosmos_support_checker::DirectedFragment::Segment;

    fn example() -> ClearanceMap {
        let path = [0, 8].map(|x| Point::try_from_i32(RawPoint32::new(x, 0)).unwrap());
        let targets = [
            Segment { start: [0, 2], end: [8, 2] },
            Segment { start: [4, -1], end: [4, 1] },
        ].map(|fragment| ClearanceTarget { fragment, threshold_nm: 2 });
        publish_segment_clearance_map(path, &targets, CancellationToken::empty(), 0).unwrap()
    }

    #[test]
    fn grouped_coverage_rejects_masked_equality_gaps_and_false_endpoints() {
        let map = example();
        let ids = [0, 0];
        let rules = [ClearanceCondition::Equal];
        let cancel = CancellationToken::empty();
        let borrowed = borrowed_bytes(&map, &ids, &rules, cancel).unwrap();
        let fixed = controls::<[Point; 2]>().unwrap();
        let ledger = ResourceLedger::new(borrowed, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
        let verify = |runs: &[u64]| group_check::frozen(&map, &ids, &rules, runs, &ledger, cancel);
        // x=2 和 x=6 的两个点属于等号解。它们之间的开区间被更近的片段遮蔽。
        verify(&[0, 2, 4, 6]).unwrap();
        for bad in [&[0, 6][..], &[0, 2], &[0, 1, 4, 6], &[0, 2, 5, 6], &[0, 1, 2, 2, 4, 6]] {
            assert_eq!(verify(bad).unwrap_err().code, ErrorCode::CandidateRejected);
        }
        ledger.seal().unwrap();
    }

    #[test]
    fn grouped_budget_and_commit_cancel_restore_the_original_ledger() {
        let map = example();
        let ids = [0, 0];
        let rules = [ClearanceCondition::Equal];
        let state = CancellationState::new();
        let token = state.token();
        let borrowed = borrowed_bytes(&map, &ids, &rules, token).unwrap();
        let inputs = size_of_val(&map) + size_of_val(&ids) + size_of_val(&rules)
            + token.borrowed_state_bytes();
        assert_eq!(borrowed, map.cost().result_allocation_bytes + inputs as u64);
        let fixed = controls::<[Point; 2]>().unwrap();
        let limit = fixed + borrowed;
        let low = ResourceLedger::new(borrowed, fixed, limit, limit).unwrap();
        let err = publish(&map, &ids, &rules, &low, token, || panic!("预算失败")).err().unwrap();
        assert_eq!(err.code, ErrorCode::BudgetExceeded);
        let ledger = ResourceLedger::new(borrowed, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
        let err = publish(&map, &ids, &rules, &ledger, token, || {
            assert!(ledger.snapshot().used > ledger.snapshot().exit);
            state.request_cancel();
        }).err().unwrap();
        assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
        for book in [low.snapshot(), ledger.snapshot()] {
            assert_eq!(book.state, LedgerState::Sealed);
            assert_eq!(book.pending, 0);
            assert_eq!(book.used, book.exit);
        }
    }
}
