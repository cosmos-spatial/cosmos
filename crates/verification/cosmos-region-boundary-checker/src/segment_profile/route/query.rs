//! 单目标或非空组已归并成一条三态序列，在每个原单元上应用同一条件。
use super::{RouteClearanceProfile, RouteDomain, RouteFeasible, RouteInterval, RouteKnot, intervals};
use crate::error::{cancel_at, capacity_error, observe_at};
use crate::region_boolean::WORKING_SET_LIMIT;
use crate::segment_profile::ClearanceCondition;
use core::mem::{size_of, size_of_val};
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_memory::{Building, Frozen, LoanBuffer, shared_query_control_cost};
use cosmos_region_boundary::segment_profile::{build_grouped, grouped_controls};
use cosmos_runtime::{
    BudgetedBuffer, BudgetedScratch, PreparedResult, ResourceLedger, resource_entry_control_cost,
    shared_result_control_cost,
};

impl<T> RouteClearanceProfile<'_, T> {
    /// 按三态条件求路径上全部极大连通分量。周期域只在实际连通时粘合。
    pub fn feasible(&self, condition: ClearanceCondition) -> Result<RouteFeasible<'_, T>> {
        self.feasible_with_cancel(condition, CancellationToken::empty())
    }

    /// @brief 在原路径参数域上求解，不把同位的独立经过合并。
    /// @pre 读取当前已签发图。多目标时条件作用于每个位置的最小裕量。
    /// @post 空解正常返回。结果借用原图，取消、容量、资源和核验失败不交付。
    /// @complexity K 个切点、R 个分量，O(K) 时间及暂存，结果 O(R+1)。
    /// @thread_safety 原图只读，工作区独占，提交前最后观察取消。
    pub fn feasible_with_cancel(
        &self, condition: ClearanceCondition, cancel: CancellationToken<'_>,
    ) -> Result<RouteFeasible<'_, T>> {
        observe_at(cancel, ErrorStage::InputValidation)?;
        let bytes = borrowed(self, cancel)?;
        observe_at(cancel, ErrorStage::ResourceAdmission)?;
        let ledger = ResourceLedger::new(bytes, controls()?, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
        run(self, condition, &ledger, cancel, || {})
    }
}

pub(super) fn borrowed<T>(profile: &RouteClearanceProfile<'_, T>, cancel: CancellationToken<'_>) -> Result<u64> {
    [size_of_val(profile), size_of_val(profile.pieces), profile.borrowed_target_bytes, cancel.borrowed_state_bytes()]
        .into_iter().try_fold(profile.words.allocation_bytes(), |total, n| {
            total.checked_add(n as u64).ok_or_else(capacity_error)
        })
}

pub(super) fn controls() -> Result<u64> {
    let local = size_of::<(
        ResourceLedger, Result<ResourceLedger>, [Result<RouteFeasible<'_>>; 8],
        [RouteKnot; 16], [RouteInterval; 6], [ClearanceCondition; 12], [&RouteClearanceProfile<'_>; 16],
        [Result<BudgetedScratch<'_, u8>>; 6], [LoanBuffer<'_, u64>; 4],
        [Result<BudgetedBuffer<'_, u64, Building>>; 4], [Result<BudgetedBuffer<'_, u64, Frozen>>; 4],
        [Result<PreparedResult<'_, u64>>; 6], [CancellationToken<'_>; 24], [Error; 28],
        [usize; 160], [u64; 96],
    )>() as u64;
    [local, grouped_controls(), shared_query_control_cost::<u64>()?, resource_entry_control_cost::<u64>()?,
        shared_result_control_cost::<u64>()?]
        .into_iter().try_fold(0, |sum, bytes| u64::checked_add(sum, bytes).ok_or_else(capacity_error))
}

pub(super) fn run<'m, T>(
    profile: &'m RouteClearanceProfile<'m, T>, condition: ClearanceCondition, ledger: &ResourceLedger,
    cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<RouteFeasible<'m, T>> {
    let result = prepare(profile, condition, ledger, cancel).and_then(|ready| {
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        let runs = ready.finish_for_return().map_err(|(error, _)| error)?;
        Ok(RouteFeasible { profile, condition, borrowed_rule_bytes: 0, runs })
    });
    if result.is_err() { ledger.seal()?; }
    result
}

pub(super) fn prepare<'l, T>(
    profile: &RouteClearanceProfile<'_, T>, condition: ClearanceCondition,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<PreparedResult<'l, u64>> {
    let cells = profile.len().checked_mul(2)
        .and_then(|n| n.checked_sub(usize::from(profile.domain == RouteDomain::Travel)))
        .ok_or_else(capacity_error)?;
    let events = profile.iter().map(|knot| {
        (knot.after().is_some(), core::iter::once((0, knot.at(), knot.after())))
    });
    let frozen = build_grouped(events, &[0], &[condition], cells, ledger, cancel)
        .map_err(cancel_at(ErrorStage::CandidateConstruction))?;
    intervals::frozen(profile, condition, frozen.as_slice(), cells, cancel)?;
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    frozen.try_prepare_shared().map_err(|(error, _)| error)
}
