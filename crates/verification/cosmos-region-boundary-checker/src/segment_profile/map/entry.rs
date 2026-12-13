use super::path::{Batch, Row};
use super::table::{Profiles, Summary};
use cosmos_region_boundary::clearance_map::Id;
use super::{check, collect::Ordered, result::*, write};
use crate::error::{capacity_error, observe_at};
use crate::region_boolean::WORKING_SET_LIMIT;
use core::mem::{size_of, size_of_val};
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_memory::{Building, Frozen, LoanBuffer};
use cosmos_pointset_checker::Point;
use cosmos_runtime::{
    BudgetedBuffer, BudgetedScratch, PreparedResult, ResourceLedger, resource_entry_control_cost,
    shared_result_control_cost,
};
use cosmos_support_checker::DirectedFragment;

/// @brief 在同一账目中核验全部目标的切点、同值组和来源差分，返回自持结果。
/// @pre 借用切片在同步调用返回前保持不变。outer 为 SDK 控制开销。
/// @post 空批有两个空组。无效目标按输入原序报错。提交前取消不交付任何分组。
/// @complexity N 个目标，J≤10N 次内部出现。O(N+J log(J+1)) 时间，O(N+J) 存储。
pub fn publish_segment_clearance_map(
    source: [Point; 2], targets: &[ClearanceTarget], cancel: CancellationToken<'_>, outer: u64,
) -> Result<ClearanceMap> {
    publish(source, targets, cancel, outer)
}

/// @brief 在一条经校验的弧上按图号及精确 t 归并，末组取实际行程终点。
/// @pre 输入借用在同步调用结束前不变。空目标仍需有效源弧。
/// @post 目标按原位置分别计数。错误、预算不足或取消时不交付任何组。
/// @complexity N 个目标，J≤51N 次内部出现。O(N+J log(J+1)) 时间，O(N+J) 存储。
pub fn publish_arc_clearance_map(
    source: DirectedFragment, targets: &[ClearanceTarget], cancel: CancellationToken<'_>, outer: u64,
) -> Result<ArcClearanceMap> {
    publish(source, targets, cancel, outer)
}

/// 单次借用按原位置给定的混合支撑，复用直段路径的独立核验与签发。
pub fn publish_segment_obstacle_map(
    source: [Point; 2], targets: &[ClearanceObstacle], cancel: CancellationToken<'_>, outer: u64,
) -> Result<ClearanceMap> {
    publish(source, targets, cancel, outer)
}

/// 对有向弧按真实图端点和图内参数处理混合目标，整圆不另设接缝。
pub fn publish_arc_obstacle_map(
    source: DirectedFragment, targets: &[ClearanceObstacle], cancel: CancellationToken<'_>, outer: u64,
) -> Result<ArcClearanceMap> {
    publish(source, targets, cancel, outer)
}

/// 依原始起点核对恰好一周的四张图，逐目标检查出发及返回点，保留独立时间端。
pub fn publish_circle_obstacle_map(
    source: CircleTraversal, targets: &[ClearanceObstacle], cancel: CancellationToken<'_>, outer: u64,
) -> Result<CircleClearanceMap> {
    publish(source, targets, cancel, outer)
}

fn publish<S: Batch, T: Copy + Into<ClearanceObstacle>>(
    source: S, targets: &[T], cancel: CancellationToken<'_>, outer: u64,
) -> Result<ClearanceMap<S>> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    source.validate()?;
    let count = u32::try_from(targets.len()).map_err(|_| capacity_error())?;
    let borrowed = size_of_val(targets).checked_add(cancel.borrowed_state_bytes())
        .and_then(|bytes| u64::try_from(bytes).ok()).ok_or_else(capacity_error)?;
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let ledger = ResourceLedger::new(borrowed, controls::<S>(outer)?, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
    run(source, targets, count, &ledger, cancel, || {})
}

fn run<S: Batch, T: Copy + Into<ClearanceObstacle>>(
    source: S, targets: &[T], count: u32, ledger: &ResourceLedger,
    cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<ClearanceMap<S>> {
    let result = prepare(source, targets, count, ledger, cancel).and_then(|(groups, prepared)| {
        let snapshot = ledger.snapshot();
        let cost = ClearanceMapCost {
            borrowed_bytes: snapshot.borrowed,
            peak_controlled_bytes: snapshot.high_water,
            result_allocation_bytes: prepared.allocation_bytes(),
        };
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        let words = prepared.finish_for_return().map_err(|(err, _)| err)?;
        Ok(ClearanceMap { source, targets: count, groups, cost, words })
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l, S: Batch, T: Copy + Into<ClearanceObstacle>>(
    source: S, targets: &[T], count: u32, ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<(usize, PreparedResult<'l, u64>)> {
    for (i, target) in targets.iter().enumerate() {
        observe_at(cancel, ErrorStage::InputValidation)?;
        (*target).into().support.validate().map_err(|error| Error {
            input_index: Some(i as u64), ..error
        })?;
    }
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let order = source.collect(targets, ledger, cancel)?;
    let groups = order.groups();
    let frozen = write::build(&order, ledger, cancel)?;
    check::frozen(&order, frozen.as_slice(), count, ledger, cancel)?;
    drop(order);
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let prepared = frozen.try_prepare_shared().map_err(|(err, _)| err)?;
    Ok((groups, prepared))
}

fn controls<S: Batch>(outer: u64) -> Result<u64> {
    // 单次复用单对数值暂存和控制链，另计排序表、游标、归组与冻结发布的完整对象。
    let local = size_of::<(
        [Result<Ordered<'_, S>>; 4], [Result<Profiles<'_, S>>; 3],
        [Result<BudgetedScratch<'_, Summary>>; 3], [Summary; 6],
        [Result<BudgetedScratch<'_, Row<S::Parameter>>>; 4], [Result<Row<S::Parameter>>; 12],
        [Result<BudgetedScratch<'_, Id>>; 4], [Result<BudgetedScratch<'_, usize>>; 4],
        [Result<BudgetedScratch<'_, u8>>; 4], [LoanBuffer<'_, u64>; 3],
        [Result<BudgetedBuffer<'_, u64, Building>>; 3], [Result<BudgetedBuffer<'_, u64, Frozen>>; 4],
        [Result<PreparedResult<'_, u64>>; 4], [Result<ClearanceMap<S>>; 6],
        [ClearanceEvent<'_, S::Parameter>; 10], [S::Parameter; 32], [S::Encoding; 12], [S; 12],
        [Id; 32], [ClearanceChange; 12], [ClearanceTarget; 12], [ClearanceObstacle; 16], [ClearanceCounts; 12],
        [usize; 192], [i64; 128], [Error; 32], [CancellationToken<'_>; 32],
    )>() as u64;
    [S::controls(outer)?, local, resource_entry_control_cost::<u64>()?, shared_result_control_cost::<u64>()?]
        .into_iter().try_fold(0, |sum, bytes| u64::checked_add(sum, bytes).ok_or_else(capacity_error))
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::collect;
    use crate::segment_profile::entry;
    use cosmos_foundation::{CancellationState, ErrorCode};
    use cosmos_pointset_checker::RawPoint32;
    use cosmos_region_boundary::segment_profile::Query;
    use cosmos_runtime::LedgerState;
    use cosmos_support_checker::DirectedFragment;

    fn inputs() -> ([Point; 2], [ClearanceTarget; 2]) {
        let path = [0, 4].map(|x| Point::try_from_i32(RawPoint32::new(x, 0)).unwrap());
        let targets = [0, 1].map(|x| ClearanceTarget {
            fragment: DirectedFragment::Segment { start: [x, 0], end: [x + 3, 0] },
            threshold_nm: 0,
        });
        (path, targets)
    }

    fn ledger(targets: &[ClearanceTarget], available: u64) -> ResourceLedger {
        let fixed = controls::<[Point; 2]>(0).unwrap();
        let borrowed = size_of_val(targets) as u64;
        let limit = fixed + borrowed + available;
        ResourceLedger::new(borrowed, fixed, limit, limit).unwrap()
    }

    #[test]
    fn map_order_rejects_a_same_position_replacement_and_missing_tail() {
        let (path, targets) = inputs();
        let book = ledger(&targets, 1_000_000);
        let cancel = CancellationToken::empty();
        entry::with_workspace(&book, cancel, |work| {
            let query = Query::new(path, targets[0].fragment, u32::MAX)?;
            let source = crate::clearance_bounds::Source::line(path)?;
            let one = entry::by_bound(source, query)?.unwrap();
            let ends = [0, 1].map(|i| one.knots()[i].parameter());
            let mut profiles = Profiles::<[Point; 2]>::new(ends, 2, &book)?;
            profiles.push(0, &one)?;
            profiles.push(1, &one)?;
            let mut ids = [0, 1, 2, 3].map(|i| Id { target: i % 2, local: (i / 2) as u8 });
            let check = |order: &[Id], exact: &mut cosmos_region_boundary::segment_profile::Exact<'_, '_>| {
                collect::check_order::<[Point; 2]>(&profiles, order, &book,
                    |a, b| exact.compare(a.0, b.0), cancel).map(|_| ())
            };
            check(&ids, work)?;
            assert_eq!(check(&ids[..3], work).unwrap_err().code, ErrorCode::CandidateRejected);
            ids[1] = ids[0];
            assert_eq!(check(&ids, work).unwrap_err().code, ErrorCode::CandidateRejected);
            Ok(())
        }).unwrap();
        book.seal().unwrap();
    }

    #[test]
    fn map_frozen_requires_the_same_representative_counts_ranges_and_ids() {
        let (path, targets) = inputs();
        let book = ledger(&targets, 1_000_000);
        let cancel = CancellationToken::empty();
        {
            let table = path.collect(&targets, &book, cancel).unwrap();
            let frozen = write::build(&table, &book, cancel).unwrap();
            let words = frozen.as_slice();
            check::frozen(&table, words, 2, &book, cancel).unwrap();
            let first = 12 * table.groups();
            // 0/2 与 0/1 数值相同，但冻结参数必须保留经核验的编码。
            for (slot, replacement) in [
                (1, 2), (8, 1), (10, 0), (11, 0), (first, words[first + 1]),
                (first + 2, words[first + 2] ^ 1),
            ] {
                let mut altered = words.to_vec();
                altered[slot] = replacement;
                let error = check::frozen(&table, &altered, 2, &book, cancel).unwrap_err();
                assert_eq!(error.code, ErrorCode::CandidateRejected);
            }
        }
        book.seal().unwrap();
    }

    #[test]
    fn map_partial_or_cancelled_payload_is_never_committed() {
        let (path, targets) = inputs();
        let limited = ledger(&targets, 0);
        let error = run(path, &targets, 2, &limited, CancellationToken::empty(), || {
            panic!("预算失败不得到达提交")
        }).err().unwrap();
        assert_eq!(error.code, ErrorCode::BudgetExceeded);
        let book = ledger(&targets, 1_000_000);
        let cancel = CancellationState::new();
        let error = run(path, &targets, 2, &book, cancel.token(), || {
            assert!(book.snapshot().used > book.snapshot().exit);
            cancel.request_cancel();
        }).err().unwrap();
        assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
        for snapshot in [limited.snapshot(), book.snapshot()] {
            assert_eq!(snapshot.state, LedgerState::Sealed);
            assert_eq!(snapshot.used, snapshot.exit);
            assert_eq!(snapshot.pending, 0);
        }
    }

    #[test]
    fn arc_map_rejects_substituted_chart_coefficients_and_rank_fields() {
        use cosmos_intersection::ArcDirection;
        let path = DirectedFragment::Arc {
            start: [5, 0], end: [3, 4], center: [0, 0], direction: ArcDirection::Clockwise,
        };
        let targets = [ClearanceTarget { fragment: path, threshold_nm: 0 }];
        let cancel = CancellationToken::empty();
        let fixed = controls::<DirectedFragment>(0).unwrap();
        let borrowed = size_of_val(&targets) as u64;
        let book = ResourceLedger::new(borrowed, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
        {
            let order = path.collect(&targets, &book, cancel).unwrap();
            let frozen = write::build(&order, &book, cancel).unwrap();
            let words = frozen.as_slice();
            check::frozen(&order, words, 1, &book, cancel).unwrap();
            assert_eq!(order.groups(), 2);
            // 尾图号、带符号高字、分支、范围、点计数以及来源均绑定实际冻结载荷。
            for slot in [14 + 9, 14 + 3, 14 + 8, 14 + 10, 14 + 12, 28] {
                let mut altered = words.to_vec();
                altered[slot] ^= 1;
                let err = check::frozen(&order, &altered, 1, &book, cancel).unwrap_err();
                assert_eq!(err.code, ErrorCode::CandidateRejected);
            }
        }
        book.seal().unwrap();
        let available = borrowed + fixed;
        let limited = ResourceLedger::new(borrowed, fixed, available, available).unwrap();
        let error = run(path, &targets, 1, &limited, cancel, || panic!("预算失败")).err().unwrap();
        assert_eq!(error.code, ErrorCode::BudgetExceeded);

        let state = CancellationState::new();
        let full = borrowed + state.token().borrowed_state_bytes() as u64;
        let ledger = ResourceLedger::new(full, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT).unwrap();
        let error = run(path, &targets, 1, &ledger, state.token(), || {
            assert!(ledger.snapshot().used > ledger.snapshot().exit);
            state.request_cancel();
        }).err().unwrap();
        assert_eq!((error.code, error.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
        for snapshot in [limited.snapshot(), ledger.snapshot()] {
            assert_eq!(snapshot.state, LedgerState::Sealed);
            assert_eq!(snapshot.used, snapshot.exit);
            assert_eq!(snapshot.pending, 0);
        }
    }

    #[test]
    fn strict_bounds_can_finish_below_one_radical_workspace_but_tangency_cannot() {
        use cosmos_intersection::ArcDirection;
        use cosmos_region_boundary::arc_profile::Exact;
        let point = |x, y| Point::try_from_i32(RawPoint32::new(x, y)).unwrap();
        let path = CircleTraversal {
            center: point(0, 0), start: point(5, 0), direction: ArcDirection::Counterclockwise,
        };
        let pair = |p, threshold_nm| ClearanceObstacle { support: ClearanceSupport::Point(p), threshold_nm };
        let mut targets = [pair(point(9, 9), 5), pair(path.center, 8)];
        let fixed = controls::<CircleTraversal>(0).unwrap();
        let borrowed = size_of_val(&targets) as u64;
        let limit = fixed + borrowed + 4 * Exact::words().unwrap() as u64 - 1;
        let book = || ResourceLedger::new(borrowed, fixed, limit, limit).unwrap();
        let cancel = CancellationToken::empty();
        let first = book();
        let map = run(path, &targets, 2, &first, cancel, || {}).unwrap();
        assert_eq!(map.len(), 2);
        for event in map.iter() {
            assert_eq!((event.at().less(), event.at().greater()), (1, 1));
        }
        assert_eq!(first.snapshot().state, LedgerState::ClosedWithResult);
        targets[1] = pair(point(0, 6), 1);
        let second = book();
        let err = run(path, &targets, 2, &second, cancel, || panic!("错误发布")).err().unwrap();
        assert_eq!(err.code, ErrorCode::BudgetExceeded);
        let snapshot = second.snapshot();
        assert_eq!(snapshot.state, LedgerState::Sealed);
        assert_eq!((snapshot.used, snapshot.pending), (snapshot.exit, 0));
    }
}
