//! 两个独立出现集合的全部材料净距命中。

use super::{RoundSupportClearance as Hit, RoundSupportClearances, boxes, distance, freeze};
use crate::closed_boxes::{Orders, Source};
use crate::error::{capacity_error, observe_at, rejected};
use crate::region_boolean::WORKING_SET_LIMIT;
use crate::round_segment_clearance::borrowed_bytes;
use crate::segment_profile::{
    ClearanceMapCost, RoundSupport, RoutePiece, blocks::Rows, entry, map::{distance as metric, feet}, route,
};
use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_memory::{BufferLayout, Building, Frozen, LoanBuffer};
use cosmos_runtime::{
    BudgetedBuffer, BudgetedScratch, PreparedResult, ResourceLedger, resource_entry_control_cost,
    shared_result_control_cost,
};

/// @brief 两侧按各自原序校验和编号。outer 覆盖门面存活的按值控制。
/// @pre 同一坐标系，直径和阈值以整纳米给出。取消令牌在本次调用内有效。
/// @post 逐对核对关系、完整性和原号后发布自持载荷。失败和取消不交付部分结果。
/// @complexity N 个输入，B 个闭盒对，K 个命中，时间 O((N+B) log(N+1))，受控存储 O(N+K)。
pub fn publish_round_support_clearances(
    input: [&[RoundSupport]; 2], threshold_nm: u64, cancel: CancellationToken<'_>, outer: u64,
) -> Result<RoundSupportClearances> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let ledger = ledger_for(input, cancel, outer)?;
    run(input, threshold_nm, &ledger, cancel, || {})
}

fn ledger_for(input: [&[RoundSupport]; 2], cancel: CancellationToken<'_>, outer: u64) -> Result<ResourceLedger> {
    let local = size_of::<([Rows<'_, Hit>; 3], [Hit; 16], [Result<RoundSupportClearances>; 8])>() as u64;
    batch_ledger(input, cancel, outer.checked_add(local).ok_or_else(capacity_error)?)
}

/// 两批筛查和单批连通共用倍坐标闭盒、精确比较和冻结字表的控制。各自另计专有状态。
pub(super) fn batch_ledger(
    input: [&[RoundSupport]; 2], cancel: CancellationToken<'_>, outer: u64,
) -> Result<ResourceLedger> {
    for side in input {
        u32::try_from(side.len()).map_err(|_| capacity_error())?;
    }
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let bytes = borrowed_bytes(input)?.checked_add(cancel.borrowed_state_bytes() as u64)
        .ok_or_else(capacity_error)?;
    ResourceLedger::new(bytes, controls(outer)?, WORKING_SET_LIMIT, WORKING_SET_LIMIT)
}

fn controls(outer: u64) -> Result<u64> {
    // 排序两轴、活动树、独立计数与闭盒回调。各数值区和追加块按实际申请另计。
    let local = size_of::<(
        [Result<Orders<'_>>; 6], [Result<BudgetedScratch<'_, Source>>; 5],
        [Result<BudgetedScratch<'_, usize>>; 10], [Result<BudgetedScratch<'_, [u32; 4]>>; 4],
        [Result<BudgetedScratch<'_, u32>>; 8], [Result<BudgetedScratch<'_, u64>>; 5],
        [route::RoundScratch<'_, '_>; 4], [Source; 20],
        [BufferLayout<u32>; 4], [LoanBuffer<'_, u32>; 6],
        [Result<BudgetedBuffer<'_, u32, Building>>; 4], [Result<BudgetedBuffer<'_, u32, Frozen>>; 6],
        [Result<PreparedResult<'_, u32>>; 6], [RoundSupport; 24], [[&[RoundSupport]; 2]; 16],
        [RoutePiece; 14], [Error; 32], [CancellationToken<'_>; 24],
        [usize; 270], [u32; 54], [i64; 170], [i128; 60],
    )>() as u64;
    [route::round_controls(outer)?, entry::controls(0)?, crate::arc_profile::controls(0)?,
        feet::controls(), metric::controls(), local, resource_entry_control_cost::<u32>()?,
        shared_result_control_cost::<u32>()?].into_iter()
        .try_fold(0u64, |n, value| n.checked_add(value).ok_or_else(capacity_error))
}

fn run(
    input: [&[RoundSupport]; 2], threshold_nm: u64, ledger: &ResourceLedger,
    cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<RoundSupportClearances> {
    let answer = prepare(input, threshold_nm, ledger, cancel).and_then(|(pairs, result)| {
        let s = ledger.snapshot();
        let cost = ClearanceMapCost {
            borrowed_bytes: s.borrowed, peak_controlled_bytes: s.high_water,
            result_allocation_bytes: result.allocation_bytes(),
        };
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        let words = result.finish_for_return().map_err(|(e, _)| e)?;
        Ok(RoundSupportClearances { words, pairs, cost })
    });
    if answer.is_err() { ledger.seal()?; }
    answer
}

/// 空侧与零直径也检查原支撑，按两侧拼接次序记录首个输入错误。
pub(crate) fn counts(input: [&[RoundSupport]; 2], cancel: CancellationToken<'_>) -> Result<[usize; 2]> {
    let mut counts = [0usize; 2];
    let mut index = 0u64;
    for (side, values) in input.iter().enumerate() {
        for value in *values {
            observe_at(cancel, ErrorStage::InputValidation)?;
            value.support.validate().map_err(|e| Error { input_index: Some(index), ..e })?;
            // 每侧至多 u32::MAX，拼接位置不到 2^33。
            if value.diameter_nm > 0 { counts[side] += 1; }
            index += 1;
        }
    }
    Ok(counts)
}

fn prepare<'l>(
    input: [&[RoundSupport]; 2], threshold_nm: u64, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<(u64, PreparedResult<'l, u32>)> {
    let counts = counts(input, cancel)?;
    let limit = counts[0].checked_mul(counts[1]).ok_or_else(capacity_error)?;
    // 输入积仅作逻辑上限。实际每行至少 12 字节，16 GiB 预算中不到 2^31 行，满足 Rows 索引界。
    let mut rows = Rows::new(ledger, limit);
    let pairs = if limit == 0 {
        0
    } else {
        // 两支撑各含一个 P0 点，最小距离不超过 2√2×10⁹ nm，截断处一定严格小于。
        let threshold = threshold_nm.min(3_000_000_000) as u32;
        let mut work = route::RoundScratch::new(ledger, cancel);
        boxes::visit(input, counts, threshold, ledger, cancel, |[i, j]| {
            let a = *input[0].get(i as usize).ok_or_else(rejected)?;
            let b = *input[1].get(j as usize).ok_or_else(rejected)?;
            let order = distance::compare([a, b], threshold, &mut work, cancel)?;
            freeze::record(&mut rows, [i, j], order)
        })?
    };
    let frozen = freeze::build(&rows, ledger, cancel)?;
    drop(rows);
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let prepared = frozen.try_prepare_shared().map_err(|(e, _)| e)?;
    Ok((pairs, prepared))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segment_profile::ClearanceSupport;
    use core::mem::size_of_val;
    use cosmos_foundation::{CancellationState, ErrorCode};
    use cosmos_pointset_checker::{Point, RawPoint32};
    use cosmos_runtime::LedgerState;

    #[test]
    fn a_late_cancel_or_tight_budget_drops_the_entire_batch_and_seals() {
        let point = |x, y| Point::try_from_i32(RawPoint32::new(x, y)).unwrap();
        let circle = |x, y| RoundSupport {
            support: ClearanceSupport::Circle { center: point(x, y), through: point(x + 5, y) },
            diameter_nm: 3,
        };
        let items = [
            circle(0, 0), circle(11, 1),
            RoundSupport { support: ClearanceSupport::Point(point(6, 1)), diameter_nm: 2 },
        ];
        let input = [&items[..2], &items[1..]];
        let state = CancellationState::new();
        let token = state.token();
        let ledger = ledger_for(input, token, 0).unwrap();
        let err = run(input, 1, &ledger, token, || state.request_cancel()).err().unwrap();
        assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
        let snapshot = ledger.snapshot();
        assert_eq!(snapshot.borrowed, (size_of_val(&items) + token.borrowed_state_bytes()) as u64);
        let limit = snapshot.high_water - 1;
        let limited = ResourceLedger::new(snapshot.borrowed, snapshot.exit, limit, limit).unwrap();
        let next = CancellationState::new();
        let err = run(input, 1, &limited, next.token(), || panic!("预算不足时不能提交")).err().unwrap();
        assert_eq!(err.code, ErrorCode::BudgetExceeded);
        for cost in [snapshot, limited.snapshot()] {
            assert_eq!((cost.state, cost.used, cost.pending), (LedgerState::Sealed, cost.exit, 0));
        }
    }
}
