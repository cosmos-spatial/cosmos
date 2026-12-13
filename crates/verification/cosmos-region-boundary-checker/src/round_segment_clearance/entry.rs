use super::{RoundSegmentClearanceCost, RoundSegmentClearances, check, count, order::{Orders, Source}, query::Query, result};
use crate::error::{cancel_at, capacity_error, observe_at};
use crate::region_boolean::WORKING_SET_LIMIT;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_memory::SharedControlLayout;
use cosmos_region_boundary::round_segment_clearance::RoundSegment;
use cosmos_runtime::{BudgetedScratch, PreparedResult, ResourceLedger, resource_entry_control_cost, shared_result_control_cost};
use core::mem::{size_of, size_of_val};

const ROW_BYTES: u64 = 2 * size_of::<u64>() as u64;

/// @brief 检查真实跨侧净距并封存自持结果。附加控制量为仍存活的 SDK 控制字节。
/// @post 错误和取消保留阶段语义。暂存及未交付载荷归还后结账。
pub fn publish_round_segment_clearances(
    input: [&[RoundSegment]; 2], threshold: u32, cancel: CancellationToken<'_>, outer: u64,
) -> Result<RoundSegmentClearances> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    for batch in input {
        u32::try_from(batch.len()).map_err(|_| capacity_error())?;
    }
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let ledger = ResourceLedger::new(borrowed_bytes(input)?, control(outer)?, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
    run(Query { input, threshold }, &ledger, cancel, || {})
}

fn run(query: Query<'_>, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    before_commit: impl FnOnce()) -> Result<RoundSegmentClearances> {
    let outcome = prepare(query, ledger, cancel).and_then(|(prepared, cost)| {
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        let words = prepared.finish_for_return().map_err(|(error, _)| error)?;
        Ok(RoundSegmentClearances { words, cost })
    });
    if outcome.is_err() { ledger.seal()?; }
    outcome
}

fn prepare<'l>(query: Query<'_>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>)
    -> Result<(PreparedResult<'l, u64>, RoundSegmentClearanceCost)> {
    let construct = cancel_at(ErrorStage::CandidateConstruction);
    let validate = cancel_at(ErrorStage::CandidateValidation);
    let mut orders = if query.direct() { None } else { Orders::build(query, ledger, cancel).map_err(construct)? };
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let max_hits = hit_limit(ledger)?;
    let (boxes, hits) = if let Some(order) = &mut orders {
        let mut expected = count::expected(query, order, ledger, cancel).map_err(validate)?;
        check::real_count(query, Some(order), expected.as_mut_slice(), max_hits, cancel).map_err(validate)?
    } else {
        check::real_count(query, None, &mut [], max_hits, cancel).map_err(validate)?
    };
    observe_at(cancel, ErrorStage::CandidateConstruction)?;
    let frozen = result::build(query, orders.as_mut(), hits, ledger, cancel).map_err(construct)?;
    drop(orders);
    check::frozen(query, frozen.as_slice(), hits, cancel).map_err(validate)?;
    let prepared = frozen.try_prepare_shared().map_err(|(error, _)| error)?;
    let snapshot = ledger.snapshot();
    let cost = RoundSegmentClearanceCost {
        closed_box_pairs: boxes,
        borrowed_bytes: snapshot.borrowed,
        peak_controlled_bytes: snapshot.high_water,
        result_allocation_bytes: prepared.allocation_bytes(),
    };
    Ok((prepared, cost))
}

/// 预算同时约束写入时的树及载荷、树归还后的共享结果控制块及载荷。
fn hit_limit(ledger: &ResourceLedger) -> Result<u64> {
    let snapshot = ledger.snapshot();
    let shared = SharedControlLayout::<u64>::for_type()?.allocation_bytes();
    let free = snapshot.reserved - snapshot.borrowed;
    let final_available = (free - snapshot.exit).checked_sub(shared).ok_or_else(|| Error {
        stage: Some(ErrorStage::ResourceAdmission),
        ..Error::new(ErrorCode::BudgetExceeded)
    })?;
    Ok((free - snapshot.used).min(final_available) / ROW_BYTES)
}

/// 两个同类型输入切片的实际地址并集。即使重叠也保留各自独立的原始编号。
pub(crate) fn borrowed_bytes<T>(input: [&[T]; 2]) -> Result<u64> {
    let range = |batch: &[T]| {
        let lo = batch.as_ptr().addr();
        let hi = lo.checked_add(size_of_val(batch)).ok_or_else(capacity_error)?;
        Ok([lo, hi])
    };
    let [[a, b], [c, d]] = [range(input[0])?, range(input[1])?];
    let overlap = b.min(d).saturating_sub(a.max(c));
    let sum = (b - a).checked_add((d - c) - overlap).ok_or_else(capacity_error)?;
    u64::try_from(sum).map_err(|_| capacity_error())
}

fn control(outer: u64) -> Result<u64> {
    // 固定控制覆盖两轴建序及扫描、Fenwick 与差集比较等活跃帧中的库控制对象。
    let local = size_of::<(
        [Result<Option<Orders<'_>>>; 3], [Option<Orders<'_>>; 2],
        // 共用建序入口的所有权移交及原号映射适配器。
        [Result<Orders<'_>>; 2], BudgetedScratch<'_, Source>, [usize; 8],
        [BudgetedScratch<'_, Source>; 3], [BudgetedScratch<'_, usize>; 6],
        [BudgetedScratch<'_, [u32; 4]>; 3], [BudgetedScratch<'_, u64>; 3],
        [Result<RoundSegmentClearances>; 4], [PreparedResult<'_, u64>; 3],
        [Query<'_>; 16], [CancellationToken<'_>; 12], [RoundSegment; 16], [usize; 128], [i128; 48], [Error; 12],
    )>() as u64;
    [outer, local, resource_entry_control_cost::<u64>()?, shared_result_control_cost::<u64>()?]
        .into_iter().try_fold(0, |a, b| u64::checked_add(a, b).ok_or_else(capacity_error))
}

#[cfg(test)]
mod tests;
