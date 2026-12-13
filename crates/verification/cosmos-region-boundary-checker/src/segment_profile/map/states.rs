//! 对同一位置独立逆向追溯每个目标的最后一次变动。已签发图是唯一依据。

use super::{locate::borrowed, location::{ClearanceLocation, ClearanceStates, decode}, path::Path};
use super::result::{ClearanceChange, ClearanceCounts, ClearanceEvent};
use crate::error::{cancel_at, capacity_error, observe_at, rejected, require};
use crate::region_boolean::WORKING_SET_LIMIT;
use core::cmp::Ordering::{self, Equal, Greater, Less};
use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_memory::{Building, Frozen, LoanBuffer, shared_query_control_cost};
use cosmos_region_boundary::clearance_location;
use cosmos_runtime::{
    BudgetedBuffer, BudgetedScratch, PreparedResult, ResourceLedger, resource_entry_control_cost,
    shared_result_control_cost,
};

impl<'m, S: Path> ClearanceLocation<'m, S> {
    /// 按输入位置展开全部来源的三态。计数已足够时可直接读取 counts()。
    pub fn states(self) -> Result<ClearanceStates<'m, S>> {
        self.states_with_cancel(CancellationToken::empty())
    }

    /// @brief 保留重复目标与同位变化。零目标返回空状态表。
    /// @pre 原图由本位置保持只读借用，状态与本次目标切片的次序对应。
    /// @post 按原序号交付，状态表借用原图。失败或提交前取消时不交付部分值。
    /// @complexity N 个目标，所查组及此前共 H 组、K 次出现，O(N+H+K) 时间和 O(N) 存储。
    /// @thread_safety 每次调用独占暂存与账目。调用结束后不保留游标。
    pub fn states_with_cancel(self, cancel: CancellationToken<'_>) -> Result<ClearanceStates<'m, S>> {
        observe_at(cancel, ErrorStage::InputValidation)?;
        let bytes = borrowed(self.map, cancel)?;
        observe_at(cancel, ErrorStage::ResourceAdmission)?;
        let ledger = ResourceLedger::new(bytes, controls::<S>()?, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
        publish(self, &ledger, cancel, || {})
    }
}

pub(super) fn publish<'m, S: Path>(
    pos: ClearanceLocation<'m, S>, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    before_commit: impl FnOnce(),
) -> Result<ClearanceStates<'m, S>> {
    let result = prepare(pos, ledger, cancel).and_then(|prepared| {
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        let values = prepared.finish_for_return().map_err(|(error, _)| error)?;
        Ok(ClearanceStates { location: pos, values })
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l, S: Path>(
    pos: ClearanceLocation<'_, S>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<PreparedResult<'l, u8>> {
    let prefix = pos.index.checked_add(1).ok_or_else(capacity_error)?;
    let groups = pos.map.iter().take(prefix).map(|group| {
        group.changes().map(|row| (row.index, row.at, row.after))
    });
    let frozen = clearance_location::states(
        pos.map.target_count(), groups, pos.index, pos.event, ledger, cancel,
    ).map_err(cancel_at(ErrorStage::CandidateConstruction))?;
    verify(pos, frozen.as_slice(), ledger, cancel)?;
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    frozen.try_prepare_shared().map_err(|(err, _)| err)
}

/// 未在当前组列出的来源，取更早的最后一次变动的右侧。首组全列保证恰好核对每个目标。
/// 逐原号对照冻结字节后，再核对所查单元的三态计数，不能只查总数。
pub(super) fn verify<S: Path>(
    pos: ClearanceLocation<'_, S>, values: &[u8], ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<()> {
    let stage = ErrorStage::CandidateValidation;
    observe_at(cancel, stage)?;
    require(values.len() == pos.map.target_count() as usize)?;
    let mut seen = BudgetedScratch::try_allocate_filled(ledger, values.len(), 0u8, cancel)
        .map_err(cancel_at(stage))?;
    let mut total = [0u32; 3];
    let mut remaining = values.len();
    for i in (0..=pos.index).rev() {
        observe_at(cancel, stage)?;
        let group = pos.map.get(i).ok_or_else(rejected)?;
        for row in group.changes() {
            observe_at(cancel, stage)?;
            let j = row.index as usize;
            let mark = seen.as_mut_slice().get_mut(j).ok_or_else(rejected)?;
            if *mark != 0 { continue; }
            let expected = match (i.cmp(&pos.index), pos.event) {
                (Equal, true) => row.at,
                _ => row.after.ok_or_else(rejected)?,
            };
            require(decode(values[j]) == Some(expected))?;
            *mark = 1;
            // 每个原号最多计一次，三类合计至多为已受检的 u32 目标数。
            total[bucket(expected)] += 1;
            remaining -= 1;
        }
        if remaining == 0 { break; }
    }
    let counts = pos.counts();
    require(remaining == 0 && total == [counts.less(), counts.equal(), counts.greater()])
}

fn bucket(order: Ordering) -> usize {
    match order { Less => 0, Equal => 1, Greater => 2 }
}

pub(super) fn controls<S: Path>() -> Result<u64> {
    let local = size_of::<(
        ResourceLedger, Result<ResourceLedger>, [ClearanceLocation<'_, S>; 12],
        [Result<ClearanceStates<'_, S>>; 6], [ClearanceEvent<'_, S::Parameter>; 10],
        [ClearanceChange; 10], [ClearanceCounts; 6], [S::Parameter; 10],
        [Result<BudgetedScratch<'_, u8>>; 5], [LoanBuffer<'_, u8>; 4],
        [Result<BudgetedBuffer<'_, u8, Building>>; 4], [Result<BudgetedBuffer<'_, u8, Frozen>>; 5],
        [Result<PreparedResult<'_, u8>>; 5], [Error; 32], [CancellationToken<'_>; 24],
        [usize; 144], [u64; 96],
    )>() as u64;
    [local, resource_entry_control_cost::<u8>()?, shared_query_control_cost::<u64>()?,
        shared_result_control_cost::<u8>()?].into_iter()
        .try_fold(0, |sum, bytes| u64::checked_add(sum, bytes).ok_or_else(capacity_error))
}
