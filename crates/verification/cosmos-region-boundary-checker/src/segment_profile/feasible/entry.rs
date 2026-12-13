use super::{ClearanceRule, FeasibleInterval, FeasibleParameters, check};
use cosmos_region_boundary::segment_profile::build_feasible;
use super::super::{ClearanceChange, ClearanceEvent, ClearanceMap, map::Path};
use crate::error::{capacity_error, observe_at};
use crate::region_boolean::WORKING_SET_LIMIT;
use core::mem::{size_of, size_of_val};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_memory::{Building, Frozen, LoanBuffer, shared_query_control_cost};
use cosmos_runtime::{
    BudgetedBuffer, BudgetedScratch, PreparedResult, ResourceLedger, resource_entry_control_cost,
    shared_result_control_cost,
};

impl<S: Path> ClearanceMap<S> {
    /// 求所有目标在同一行程位置满足各自下限的完整可行集。空规则与空目标对应时全域可行。
    pub fn feasible(&self, rules: &[ClearanceRule]) -> Result<FeasibleParameters<'_, S>> {
        self.feasible_with_cancel(rules, CancellationToken::empty())
    }

    /// @brief 按原目标顺序合取净距规则，返回全部连续分量，包括孤立点和开端。
    /// @pre 每个原目标恰有一项规则，长度不符返回输入合同错误。
    /// @post 空解为成功的空结果。结果借用本图，不借用规则。错误或取消时无部分结果。
    /// @complexity N 个来源、H 组和 K 次变动。时间 O(N+H+K)，暂存 O(N+H)，结果 O(R)。
    /// @thread_safety 输入保持只读，每次调用独占账目及暂存，提交前观察取消。
    pub fn feasible_with_cancel(
        &self, rules: &[ClearanceRule], cancel: CancellationToken<'_>,
    ) -> Result<FeasibleParameters<'_, S>> {
        observe_at(cancel, ErrorStage::InputValidation)?;
        if rules.len() != self.target_count() as usize { return Err(invalid()); }
        observe_at(cancel, ErrorStage::ResourceAdmission)?;
        let borrowed = borrowed_bytes(self, rules, cancel)?;
        let ledger = ResourceLedger::new(borrowed, controls::<S>()?, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
        publish(self, rules, &ledger, cancel, || {})
    }
}

pub(super) fn invalid() -> Error {
    Error {
        code: ErrorCode::ContractMismatch, stage: Some(ErrorStage::InputValidation), input_index: None,
    }
}

fn publish<'m, S: Path>(
    map: &'m ClearanceMap<S>, rules: &[ClearanceRule], ledger: &ResourceLedger,
    cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<FeasibleParameters<'m, S>> {
    finish(map, prepare(map, rules, ledger, cancel), ledger, cancel, before_commit)
}

pub(super) fn finish<'m, S: Path>(
    map: &'m ClearanceMap<S>, candidate: Result<PreparedResult<'_, u64>>, ledger: &ResourceLedger,
    cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<FeasibleParameters<'m, S>> {
    let result = candidate.and_then(|ready| {
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        let runs = ready.finish_for_return().map_err(|(error, _)| error)?;
        Ok(FeasibleParameters { map, runs })
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l, S: Path>(
    map: &ClearanceMap<S>, rules: &[ClearanceRule], ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<PreparedResult<'l, u64>> {
    let cells = map.len().checked_mul(2).and_then(|n| n.checked_sub(1)).ok_or_else(capacity_error)?;
    let groups = map.iter().map(|group| {
        let changes = group.changes().map(|row| (row.index, row.at, row.after));
        (group.after().is_some(), changes)
    });
    let frozen = build_feasible(groups, rules, cells, ledger, cancel)
        .map_err(crate::error::cancel_at(ErrorStage::CandidateConstruction))?;
    check::frozen(map, rules, frozen.as_slice(), ledger, cancel)?;
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    frozen.try_prepare_shared().map_err(|(error, _)| error)
}

fn borrowed_bytes<S: Path>(
    map: &ClearanceMap<S>, rules: &[ClearanceRule], cancel: CancellationToken<'_>,
) -> Result<u64> {
    let values = [size_of_val(map), size_of_val(rules), cancel.borrowed_state_bytes()];
    values.into_iter().try_fold(map.cost().result_allocation_bytes, |total, bytes| {
        total.checked_add(bytes as u64).ok_or_else(capacity_error)
    })
}

pub(super) fn controls<S: Path>() -> Result<u64> {
    // 规则与原图按借用计。两次扫描顺序执行，分别覆盖定容对象、失败返回与移交槽。
    let local = size_of::<(
        ResourceLedger, Result<ResourceLedger>, [Result<FeasibleParameters<'_, S>>; 6],
        [ClearanceEvent<'_, S::Parameter>; 12], [ClearanceChange; 12], [FeasibleInterval<S::Parameter>; 6],
        [Result<BudgetedScratch<'_, u8>>; 8], [Result<BudgetedScratch<'_, u64>>; 4],
        [Result<BudgetedScratch<'_, i64>>; 4], [LoanBuffer<'_, u64>; 4],
        [Result<BudgetedBuffer<'_, u64, Building>>; 3], [Result<BudgetedBuffer<'_, u64, Frozen>>; 5],
        [Result<PreparedResult<'_, u64>>; 5], [Error; 32], [CancellationToken<'_>; 24],
        [usize; 256], [u64; 128],
    )>() as u64;
    [local, resource_entry_control_cost::<u64>()?, shared_query_control_cost::<u64>()?,
        shared_result_control_cost::<u64>()?]
        .into_iter().try_fold(0, |sum, bytes| u64::checked_add(sum, bytes).ok_or_else(capacity_error))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segment_profile::{ClearanceTarget, publish_segment_clearance_map};
    use cosmos_foundation::CancellationState;
    use cosmos_pointset_checker::{Point, RawPoint32};
    use cosmos_runtime::LedgerState;
    use cosmos_support_checker::DirectedFragment;

    fn crossing() -> ClearanceMap {
        let source = [0, 2].map(|x| Point::try_from_i32(RawPoint32::new(x, 0)).unwrap());
        let target = ClearanceTarget {
            fragment: DirectedFragment::Segment { start: [1, -1], end: [1, 1] }, threshold_nm: 0,
        };
        publish_segment_clearance_map(source, &[target], CancellationToken::empty(), 0).unwrap()
    }

    #[test]
    fn rejected_holes_false_positives_and_nonmaximal_components() {
        let map = crossing();
        let rules = [ClearanceRule::StrictlyGreater];
        let cancel = CancellationToken::empty();
        let bytes = borrowed_bytes(&map, &rules, cancel).unwrap();
        let ledger = ResourceLedger::new(bytes, controls::<[Point; 2]>().unwrap(), WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
        let verify = |pairs: &[u64]| check::frozen(&map, &rules, pairs, &ledger, cancel);
        // 唯一禁止单元为中间点 2。两侧都含端点，不能丢失另一侧或跨过禁止点。
        verify(&[0, 1, 3, 4]).unwrap();
        for pairs in [&[0, 4][..], &[0, 1], &[0, 0, 1, 1, 3, 4], &[0, 1, 3, 5], &[]] {
            assert_eq!(verify(pairs).unwrap_err().code, ErrorCode::CandidateRejected);
        }
        ledger.seal().unwrap();
    }

    #[test]
    fn borrowed_inputs_budget_failure_and_cancel_before_publication() {
        let map = crossing();
        let rules = [ClearanceRule::AtLeast];
        let empty = CancellationToken::empty();
        let state = CancellationState::new();
        let cancel = state.token();
        let bytes = borrowed_bytes(&map, &rules, empty).unwrap();
        let full = borrowed_bytes(&map, &rules, cancel).unwrap();
        assert_eq!(full - bytes, cancel.borrowed_state_bytes() as u64);
        assert_eq!(bytes, map.cost().result_allocation_bytes + (size_of_val(&map) + size_of_val(&rules)) as u64);
        let fixed = controls::<[Point; 2]>().unwrap();
        let limited = ResourceLedger::new(bytes, fixed, bytes + fixed, bytes + fixed).unwrap();
        let failure = publish(&map, &rules, &limited, empty, || panic!("预算失败不得提交"));
        assert_eq!(failure.err().unwrap().code, ErrorCode::BudgetExceeded);
        let ledger = ResourceLedger::new(full, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
        let failure = publish(&map, &rules, &ledger, cancel, || {
            assert!(ledger.snapshot().used > fixed);
            state.request_cancel();
        });
        let error = failure.err().unwrap();
        assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
        for book in [limited.snapshot(), ledger.snapshot()] {
            assert_eq!(book.state, LedgerState::Sealed);
            assert_eq!(book.used, book.exit);
            assert_eq!(book.pending, 0);
        }
    }
}
