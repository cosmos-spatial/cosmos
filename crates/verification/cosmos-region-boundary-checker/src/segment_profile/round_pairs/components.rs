//! 同批圆盘缓冲的闭集或并集内部连通关系。只交付代表与见证边。

use super::{RoundSupportComponents, RoundSupportConnectivity as Mode, contact, dimension, entry, forest};
use crate::error::{cancel_at, capacity_error, observe_at};
use crate::segment_profile::{ClearanceMapCost, RoundSupport};
use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_region_boundary::round_components;
use cosmos_runtime::{PreparedResult, ResourceLedger};

/// @brief 所有正直径出现按闭材料的普通交判定连通。孤立的正直径出现单独成组。
/// @pre 同一坐标系，outer 已覆盖门面存活控制。单调用独占账目与数值区。
/// @post 校验所有出现和冻结见证，取消或失败不交付部分分组。
/// @complexity N 项、B 个实际展开的有序盒对，O((N+B) log(N+1)) 时间，O(N) 存储。
pub fn publish_round_support_components(
    input: &[RoundSupport], cancel: CancellationToken<'_>, outer: u64,
) -> Result<RoundSupportComponents> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let ledger = ledger_for(input, Mode::Closed, cancel, outer)?;
    run(input, Mode::Closed, &ledger, cancel, || {})
}

/// @brief 材料先取并集再取内部。单个正直径图元的内部连通，所属分量唯一。
/// @pre 原号、直径与控制同闭集入口。只按当前平面几何分组。
/// @post 共享非零曲段或面积时可直接连边。只在有限点相遇的两个图组保持分离。
/// @complexity 与闭集模式相同，圆图判维工作区单次调用内独占复用。
pub fn publish_round_support_interior_components(
    input: &[RoundSupport], cancel: CancellationToken<'_>, outer: u64,
) -> Result<RoundSupportComponents> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let ledger = ledger_for(input, Mode::UnionInterior, cancel, outer)?;
    run(input, Mode::UnionInterior, &ledger, cancel, || {})
}

fn ledger_for(
    input: &[RoundSupport], connectivity: Mode, cancel: CancellationToken<'_>, outer: u64,
) -> Result<ResourceLedger> {
    let local = size_of::<(
        [Result<RoundSupportComponents>; 8], [RoundSupport; 18], [Option<(u32, RoundSupport)>; 6],
        [&[RoundSupport]; 16], [&[[u32; 2]]; 8], [&[u32]; 16], [Result<(usize, usize, PreparedResult<'_, u32>)>; 5],
        [usize; 96], [u32; 48], [Error; 16], [CancellationToken<'_>; 14],
    )>() as u64;
    // 只在并集内部模式中持有普通交判维工作区及对应的圆行程控制。
    let extra = match connectivity {
        Mode::Closed => 0,
        Mode::UnionInterior => dimension::controls(),
    };
    let modes = size_of::<([Mode; 12], [usize; 16])>() as u64;
    let control = [outer, local, modes, extra, forest::controls(), round_components::controls()].into_iter()
        .try_fold(0u64, |a, b| a.checked_add(b).ok_or_else(capacity_error))?;
    // 同一切片只借一次，后续异组扫描的两个角色都来自该借用。
    entry::batch_ledger([input, &[]], cancel, control)
}

fn run(
    input: &[RoundSupport], connectivity: Mode, ledger: &ResourceLedger,
    cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<RoundSupportComponents> {
    let answer = prepare(input, connectivity, ledger, cancel).and_then(|(materials, groups, result)| {
        let s = ledger.snapshot();
        let cost = ClearanceMapCost {
            borrowed_bytes: s.borrowed, peak_controlled_bytes: s.high_water,
            result_allocation_bytes: result.allocation_bytes(),
        };
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        let words = result.finish_for_return().map_err(|(e, _)| e)?;
        Ok(RoundSupportComponents {
            words, sources: input.len(), materials, groups, cost, connectivity,
        })
    });
    if answer.is_err() { ledger.seal()?; }
    answer
}

fn prepare<'l>(
    input: &[RoundSupport], connectivity: Mode, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<(usize, usize, PreparedResult<'l, u32>)> {
    let [materials, _] = entry::counts([input, &[]], cancel)?;
    let forest = contact::find(input, materials, connectivity, ledger, cancel)?;
    let groups = forest.groups();
    let active = input.iter().map(|v| v.diameter_nm != 0);
    let frozen = round_components::freeze(active, forest.edges(), ledger, cancel)
        .map_err(cancel_at(ErrorStage::CandidateConstruction))?;
    forest.verify(input, frozen.as_slice(), cancel)?;
    drop(forest);
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let result = frozen.try_prepare_shared().map_err(|(e, _)| e)?;
    Ok((materials, groups, result))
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
    fn sparse_groups_release_both_scan_and_forest_at_budget_failure_or_late_cancel() {
        let point = |x, y| Point::try_from_i32(RawPoint32::new(x, y)).unwrap();
        let circle = |x, y| RoundSupport {
            support: ClearanceSupport::Circle { center: point(x, y), through: point(x + 5, y) },
            diameter_nm: 3,
        };
        let items = [
            circle(0, 0), circle(11, 1),
            RoundSupport { support: ClearanceSupport::Point(point(6, 1)), diameter_nm: 2 },
        ];
        let input = &items[..];
        for mode in [Mode::Closed, Mode::UnionInterior] {
            check_exit(input, mode);
        }
    }

    fn check_exit(input: &[RoundSupport], mode: Mode) {
        let state = CancellationState::new();
        let token = state.token();
        let ledger = ledger_for(input, mode, token, 0).unwrap();
        let err = run(input, mode, &ledger, token, || state.request_cancel()).err().unwrap();
        assert_eq!((err.code, err.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
        let snapshot = ledger.snapshot();
        assert_eq!(snapshot.borrowed, (size_of_val(input) + token.borrowed_state_bytes()) as u64);
        let limit = snapshot.high_water - 1;
        let limited = ResourceLedger::new(snapshot.borrowed, snapshot.exit, limit, limit).unwrap();
        let next = CancellationState::new();
        let err = run(input, mode, &limited, next.token(), || panic!("预算不足时不能提交")).err().unwrap();
        assert_eq!(err.code, ErrorCode::BudgetExceeded);
        for cost in [snapshot, limited.snapshot()] {
            assert_eq!((cost.state, cost.used, cost.pending), (LedgerState::Sealed, cost.exit, 0));
        }
    }
}
