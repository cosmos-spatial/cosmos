//! 从实际达值分量中取原位置。孤立内极小与所在的开区间共享单元号，不能共用取样范围。

use super::{RouteFeasibleNearest, RouteLocation, RouteOptimalInterval, RoutePosition, RouteVisit};
use super::{locate, ratio};
use crate::error::{capacity_error, observe_at, rejected, require};
use crate::region_boolean::WORKING_SET_LIMIT;
use crate::segment_profile::{ClearancePoint, map::point_order};
use core::{cmp::Ordering::Equal, mem::{size_of, size_of_val}};
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_memory::shared_query_control_cost;
use cosmos_runtime::ResourceLedger;

impl<T, C> RouteFeasibleNearest<'_, T, C> {
    /// 在第 index 个最优分量中取分母最小的有理参数，同分母优先原路径上最早的时刻。
    pub fn simplest_ratio(&self, index: usize, max_denominator: u32) -> Result<Option<RouteLocation<'_, T>>> {
        self.simplest_ratio_with_cancel(index, max_denominator, CancellationToken::empty())
    }

    /// @brief 只选实际达值位置。直段取插值参数，圆片取图内半角正切，接头取出发身份。
    /// @pre 分量号从零开始且必须存在，分母上限 M 为正。未达下确界时无有效分量号。
    /// @post 返回原图的精确位置。None 表示本分量内无符合上限的分数。取消和资源错误不交付。
    /// @complexity K 个切点，O(log(M+1)+log(K+1)) 次精确比较。同步独占定容字区。
    pub fn simplest_ratio_with_cancel(
        &self, index: usize, max_denominator: u32, cancel: CancellationToken<'_>,
    ) -> Result<Option<RouteLocation<'_, T>>> {
        observe_at(cancel, ErrorStage::InputValidation)?;
        ratio::validate(index, self.len(), max_denominator)?;
        observe_at(cancel, ErrorStage::ResourceAdmission)?;
        let ledger = budget(self, cancel)?;
        run(self, index, max_denominator, &ledger, cancel, || {})
    }
}

fn budget<T, C>(
    answer: &RouteFeasibleNearest<'_, T, C>, cancel: CancellationToken<'_>,
) -> Result<ResourceLedger> {
    let (memory, base) = locate::base(answer.set.profile, Some(answer.set), cancel)?;
    let bytes = memory.checked_add(size_of_val(answer) as u64)
        .and_then(|x| x.checked_add(answer.runs.allocation_bytes())).ok_or_else(capacity_error)?;
    // 取样控制已涵盖直段和圆图的基础判号。另计分量原像、额外共享读取和跨点判号。
    let local = size_of::<(
        [RouteOptimalInterval; 6], [Result<RouteVisit>; 14], [ClearancePoint; 24],
        [RoutePosition; 18], [Result<Option<RouteLocation<'_, T>>>; 8],
        [Error; 16], [CancellationToken<'_>; 16], [usize; 128], [i128; 164],
    )>() as u64;
    let controls = [ratio::controls::<T>(base)?, local, shared_query_control_cost::<u64>()?, point_order::controls()]
        .into_iter().try_fold(0u64, |n, x| n.checked_add(x).ok_or_else(capacity_error))?;
    ResourceLedger::new(bytes, controls, WORKING_SET_LIMIT, WORKING_SET_LIMIT)
}

fn run<'a, T, C>(
    answer: &'a RouteFeasibleNearest<'a, T, C>, index: usize, limit: u32, ledger: &ResourceLedger,
    cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<Option<RouteLocation<'a, T>>> {
    let result = (|| {
        let [a, b] = ratio::bounds(answer.runs.as_slice(), index)?;
        let interval = answer.get(index).ok_or_else(rejected)?;
        let candidate = if interval.is_singleton() {
            let pos = interval.start().position();
            let only = (pos.parameter, true);
            ratio::within(only, only, limit, ledger, cancel)?
                .map(|parameter| RoutePosition { piece: pos.piece, parameter })
        } else {
            // 所有入选的整段内部均为常值。首尾粘合时第一段已含最早的 0/1。
            ratio::choose(answer.set, a, b, limit, ledger, cancel)?
        };
        let Some(pos) = candidate else { return Ok(None); };
        Ok(Some(confirm(answer, [a, b], pos, ledger, cancel)?))
    })();
    ledger.seal()?;
    let hit = result?;
    before_commit();
    observe_at(cancel, ErrorStage::Commit)?;
    Ok(hit)
}

/// 同一开单元中的可行点可能比唯一投影更远。必须再核对到同一参考点的实值距离。
fn confirm<'a, T, C>(
    answer: &'a RouteFeasibleNearest<'a, T, C>, bounds: [usize; 2], pos: RoutePosition,
    ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<RouteLocation<'a, T>> {
    let hit = ratio::confirm(answer.set, bounds, pos, ledger, cancel)?;
    let pair = [hit.point, answer.witness.point()];
    require(point_order::compare(pair, answer.reference, &mut None, ledger, cancel)? == Equal)?;
    Ok(hit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::segment_profile::{ClearanceCondition, ClearanceObstacle, ClearanceParameter, ClearanceSupport};
    use crate::segment_profile::route::{RouteDomain, RouteParameter, RoutePiece, entry};
    use cosmos_foundation::{CancellationState, ErrorCode};
    use cosmos_pointset_checker::{Point, RawPoint32};
    use cosmos_runtime::LedgerState;

    fn p(x: i32) -> Point { Point::try_from_i32(RawPoint32::new(x, 1)).unwrap() }

    #[test]
    fn the_right_open_cell_can_still_contain_the_wrong_point() {
        let pieces = [RoutePiece::Line([p(0), p(9)]), RoutePiece::Line([p(9), p(0)])];
        let token = CancellationToken::empty();
        let target = ClearanceObstacle { support: ClearanceSupport::Point(Point::default()), threshold_nm: 0 };
        let map = entry::publish_route_clearance_profile(&pieces, RouteDomain::Loop, target, token, 0).unwrap();
        let set = map.feasible(ClearanceCondition::AtLeast).unwrap();
        let best = set.nearest_to(p(3)).unwrap().unwrap();
        let ledger = budget(&best, token).unwrap();
        let at = |piece, n, d| RoutePosition {
            piece, parameter: RouteParameter::Line(ClearanceParameter::from_ratio(n, d).unwrap()),
        };
        let cells = ratio::bounds(best.runs.as_slice(), 0).unwrap();
        assert_eq!(cells, [1, 1]);
        confirm(&best, cells, at(0, 1, 3), &ledger, token).unwrap();
        for other in [at(0, 1, 2), at(1, 2, 3)] {
            let e = confirm(&best, cells, other, &ledger, token).err().unwrap();
            assert_eq!(e.code, ErrorCode::CandidateRejected);
        }
        ledger.seal().unwrap();
    }

    #[test]
    fn holds_both_results_and_releases_all_work_before_the_last_cancel_check() {
        let pieces = [RoutePiece::Line([p(0), p(9)])];
        let state = CancellationState::new();
        let token = state.token();
        let target = ClearanceObstacle { support: ClearanceSupport::Point(Point::default()), threshold_nm: 0 };
        let map = entry::publish_route_clearance_profile(&pieces, RouteDomain::Travel, target, token, 0).unwrap();
        let set = map.feasible(ClearanceCondition::AtLeast).unwrap();
        let best = set.nearest_to(p(3)).unwrap().unwrap();
        let ledger = budget(&best, token).unwrap();
        let s = ledger.snapshot();
        assert_eq!(s.borrowed, locate::base(&map, Some(&set), token).unwrap().0
            + size_of_val(&best) as u64 + best.runs.allocation_bytes());
        let cap = s.high_water;
        let limited = ResourceLedger::new(s.borrowed, s.exit, cap, cap).unwrap();
        let e = run(&best, 0, 3, &limited, token, || panic!("超出预算")).err().unwrap();
        assert_eq!(e.code, ErrorCode::BudgetExceeded);
        let e = run(&best, 0, 3, &ledger, token, || {
            assert_eq!(ledger.snapshot().state, LedgerState::Sealed);
            state.request_cancel();
        }).err().unwrap();
        assert_eq!((e.code, e.stage), (ErrorCode::Cancelled, Some(ErrorStage::Commit)));
        for book in [limited, ledger] {
            let s = book.snapshot();
            assert_eq!((s.state, s.used, s.pending), (LedgerState::Sealed, s.exit, 0));
        }
    }
}
