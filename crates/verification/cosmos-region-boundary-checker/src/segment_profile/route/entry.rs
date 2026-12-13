use super::{RouteClearanceProfile, RouteDomain, RouteKnot, RoutePiece, check, collect};
use super::collect::Original;
use crate::arc_profile;
use crate::error::{cancel_at, capacity_error, observe_at};
use crate::region_boolean::WORKING_SET_LIMIT;
use crate::segment_profile::{ClearanceMapCost, ClearanceObstacle, blocks::Rows, entry};
use core::mem::{size_of, size_of_val};
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_memory::{Building, Frozen, LoanBuffer};
use cosmos_region_boundary::route_profile::{self, Input};
use cosmos_runtime::{
    BudgetedBuffer, BudgetedScratch, PreparedResult, ResourceLedger, resource_entry_control_cost,
    shared_result_control_cost,
};

/// @brief 仅对同次调用的路径和目标交付完整分段，原输入顺序解释所有局部坐标。
/// @pre outer 计入仍存活的门面控制。调用者须在返回值存活期间保持片序列不变。
/// @post 全部切点和两侧身份均已核对。失败或提交前取消不交付任何前缀。
/// @complexity N 片、J 个内部切点，时间和受控存储 O(N+J)。同步独占单一工作区。
pub fn publish_route_clearance_profile<'a>(
    pieces: &'a [RoutePiece], domain: RouteDomain, obstacle: ClearanceObstacle,
    cancel: CancellationToken<'_>, outer: u64,
) -> Result<RouteClearanceProfile<'a>> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let memory = borrowed(pieces, cancel)?;
    let ledger = ResourceLedger::new(memory, controls(outer)?, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
    run(pieces, domain, obstacle, &ledger, cancel, || {})
}

pub(super) fn borrowed(pieces: &[RoutePiece], cancel: CancellationToken<'_>) -> Result<u64> {
    size_of_val(pieces).checked_add(cancel.borrowed_state_bytes())
        .and_then(|bytes| u64::try_from(bytes).ok()).ok_or_else(capacity_error)
}

pub(super) fn controls(outer: u64) -> Result<u64> {
    // 两类数值工作按原单对控制上界计，另计完整暂存块所有者、核对值及冻结交付控制。
    let local = size_of::<(
        [Result<Rows<'_, Original>>; 6], [Result<BudgetedScratch<'_, Original>>; 5],
        [Result<BudgetedScratch<'_, u32>>; 4], [Result<Original>; 16], [Result<Input>; 16],
        [Result<RouteKnot>; 12], [RoutePiece; 16], [&[RoutePiece]; 16], [RouteDomain; 12],
        [ClearanceObstacle; 14], [LoanBuffer<'_, u64>; 4],
        [Result<BudgetedBuffer<'_, u64, Building>>; 4], [Result<BudgetedBuffer<'_, u64, Frozen>>; 5],
        [Result<PreparedResult<'_, u64>>; 6], [Result<RouteClearanceProfile<'_>>; 8],
        [CancellationToken<'_>; 32], [Error; 32], [usize; 192], [u64; 160],
    )>() as u64;
    [entry::controls(outer)?, arc_profile::controls(0)?, local,
        resource_entry_control_cost::<u64>()?, shared_result_control_cost::<u64>()?]
        .into_iter().try_fold(0, |sum, bytes| u64::checked_add(sum, bytes).ok_or_else(capacity_error))
}

pub(super) fn run<'a>(
    pieces: &'a [RoutePiece], domain: RouteDomain, obstacle: ClearanceObstacle, ledger: &ResourceLedger,
    cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<RouteClearanceProfile<'a>> {
    let result = prepare(pieces, domain, obstacle, ledger, cancel).and_then(|(len, prepared)| {
        let snapshot = ledger.snapshot();
        let cost = ClearanceMapCost {
            borrowed_bytes: snapshot.borrowed,
            peak_controlled_bytes: snapshot.high_water,
            result_allocation_bytes: prepared.allocation_bytes(),
        };
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        let words = prepared.finish_for_return().map_err(|(error, _)| error)?;
        Ok(RouteClearanceProfile {
            pieces, domain, source: obstacle, borrowed_target_bytes: 0, len, words, cost,
        })
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l>(
    pieces: &[RoutePiece], domain: RouteDomain, obstacle: ClearanceObstacle, ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<(usize, PreparedResult<'l, u64>)> {
    collect::validate(pieces, domain, obstacle, cancel)?;
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let rows = collect::collect(pieces, obstacle, ledger, cancel)?;
    freeze(pieces, domain, rows, ledger, cancel)
}

/// 只接受已按原片逐一核对的完整局部表。单目标与组裕量共用相同的接头核销及冻结移交。
pub(super) fn freeze<'l>(
    pieces: &[RoutePiece], domain: RouteDomain, rows: Rows<'l, Original>,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<(usize, PreparedResult<'l, u64>)> {
    let periodic = domain == RouteDomain::Loop;
    let count = rows.len().checked_sub(pieces.len()).and_then(|n| n.checked_add(usize::from(!periodic)))
        .ok_or_else(capacity_error)?;
    observe_at(cancel, ErrorStage::CandidateConstruction)?;
    let frozen = route_profile::build(
        rows.len(), count, periodic, |i| rows.get(i)?.input(), ledger, cancel,
    ).map_err(cancel_at(ErrorStage::CandidateConstruction))?;
    check::frozen(pieces, domain, &rows, frozen.as_slice(), count, cancel)?;
    drop(rows);
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let prepared = frozen.try_prepare_shared().map_err(|(error, _)| error)?;
    Ok((count, prepared))
}
