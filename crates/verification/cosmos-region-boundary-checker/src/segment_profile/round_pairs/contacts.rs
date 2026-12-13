//! 同批闭材料普通交的最高维。

use super::{RoundSupportContact as Contact, RoundSupportContacts, boxes, dimension::{self, Work}, entry, freeze};
use crate::error::{capacity_error, observe_at, rejected, require};
use crate::segment_profile::{ClearanceMapCost, RoundSupport, blocks::Rows};
use core::mem::size_of;
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_region_boundary::RegionIntersectionDimension::Empty;
use cosmos_runtime::{PreparedResult, ResourceLedger};

/// @brief 核实所有直接接触的不同原号对及普通交最高维。
/// @pre 同一坐标系，outer 已覆盖门面存活控制。单调用独占账目与数值区。
/// @post 校验所有出现和冻结关系，取消或失败不交付部分结果。
/// @complexity N 项、B 个无序盒对，K 个接触，O((N+B) log(N+1)) 时间，O(N+K) 存储。
pub fn publish_round_support_contacts(
    input: &[RoundSupport], cancel: CancellationToken<'_>, outer: u64,
) -> Result<RoundSupportContacts> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let ledger = ledger_for(input, cancel, outer)?;
    run(input, &ledger, cancel, || {})
}

fn ledger_for(input: &[RoundSupport], cancel: CancellationToken<'_>, outer: u64) -> Result<ResourceLedger> {
    // 复用输入、闭盒和单片距离控制，另计普通交的专有记录、工作区持有者与交付。
    let local = size_of::<(
        [Rows<'_, Contact>; 3], [Contact; 16], [Result<RoundSupportContacts>; 8],
        [Result<(u64, PreparedResult<'_, u32>)>; 5],
    )>() as u64;
    let control = outer.checked_add(local).and_then(|n| n.checked_add(dimension::controls()))
        .ok_or_else(capacity_error)?;
    entry::batch_ledger([input, &[]], cancel, control)
}

fn run(
    input: &[RoundSupport], ledger: &ResourceLedger, cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<RoundSupportContacts> {
    let answer = prepare(input, ledger, cancel).and_then(|(pairs, result)| {
        let s = ledger.snapshot();
        let cost = ClearanceMapCost {
            borrowed_bytes: s.borrowed, peak_controlled_bytes: s.high_water,
            result_allocation_bytes: result.allocation_bytes(),
        };
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        let words = result.finish_for_return().map_err(|(e, _)| e)?;
        Ok(RoundSupportContacts { words, pairs, cost })
    });
    if answer.is_err() { ledger.seal()?; }
    answer
}

fn prepare<'l>(
    input: &[RoundSupport], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<(u64, PreparedResult<'l, u32>)> {
    let [count, _] = entry::counts([input, &[]], cancel)?;
    let limit = count.checked_mul(count.saturating_sub(1)).ok_or_else(capacity_error)? / 2;
    // 上限只用于拒绝异常行数。受控预算可容纳的实际行数远小于 Rows 的索引域。
    let mut rows = Rows::new(ledger, limit);
    let mut pairs = 0u64;
    if count >= 2 {
        let mut work = Work::new(ledger, cancel);
        let all = boxes::visit([input; 2], [count; 2], 0, ledger, cancel, |indices @ [i, j]| {
            if i >= j { return Ok(()); }
            pairs = pairs.checked_add(1).ok_or_else(capacity_error)?;
            let a = *input.get(i as usize).ok_or_else(rejected)?;
            let b = *input.get(j as usize).ok_or_else(rejected)?;
            let dimension = work.classify([a, b])?;
            if dimension != Empty { freeze::push(&mut rows, Contact { indices, dimension })?; }
            Ok(())
        })?;
        // 每个非空原号有一个自配对，每个异号无序盒对产生两个方向。
        require(pairs.checked_mul(2).and_then(|n| n.checked_add(count as u64)) == Some(all))?;
    }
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
    fn a_cancelled_or_oversized_contact_table_is_never_published() {
        let point = |x, y| Point::try_from_i32(RawPoint32::new(x, y)).unwrap();
        let circle = |x, y| RoundSupport {
            support: ClearanceSupport::Circle { center: point(x, y), through: point(x + 5, y) },
            diameter_nm: 3,
        };
        let items = [
            circle(0, 0), circle(11, 1), circle(13, 0),
            RoundSupport { support: ClearanceSupport::Point(point(6, 1)), diameter_nm: 2 },
        ];
        let input = &items[..];
        let state = CancellationState::new();
        let token = state.token();
        let ledger = ledger_for(input, token, 0).unwrap();
        let err = run(input, &ledger, token, || state.request_cancel()).err().unwrap();
        assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
        let snapshot = ledger.snapshot();
        assert_eq!(snapshot.borrowed, (size_of_val(&items) + token.borrowed_state_bytes()) as u64);
        let limit = snapshot.high_water - 1;
        let limited = ResourceLedger::new(snapshot.borrowed, snapshot.exit, limit, limit).unwrap();
        let next = CancellationState::new();
        let err = run(input, &limited, next.token(), || panic!("预算不足时不能提交")).err().unwrap();
        assert_eq!(err.code, ErrorCode::BudgetExceeded);
        for cost in [snapshot, limited.snapshot()] {
            assert_eq!((cost.state, cost.used, cost.pending), (LedgerState::Sealed, cost.exit, 0));
        }
    }
}
