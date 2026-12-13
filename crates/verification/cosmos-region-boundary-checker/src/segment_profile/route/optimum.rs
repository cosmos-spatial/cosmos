//! 单目标和目标组共用的复合路径最优位置。只在全部下界和原像核验之后提交。

use super::{RouteDomain, RouteFeasible, RouteFeasibleNearest, RouteLocation, RouteOptimalInterval};
use super::{RouteKnot, RouteParameter, RoutePiece, RoutePosition, RouteVisit};
use super::{locate, optimum_cells, optimum_check, optimum_view::View};
use crate::arc_profile;
use crate::error::{cancel_at, capacity_error, observe_at, rejected};
use crate::region_boolean::WORKING_SET_LIMIT;
use crate::segment_profile::{ClearancePoint, entry, map::{feet, point_order}};
use core::{cmp::Ordering::Equal, mem::size_of};
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_memory::{Building, Frozen, LoanBuffer, shared_query_control_cost};
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::{arc_profile as arc, segment_profile::{self as line, RouteTrial}};
use cosmos_runtime::{
    BudgetedBuffer, BudgetedScratch, PreparedResult, ResourceLedger, resource_entry_control_cost,
    shared_result_control_cost,
};

impl<T, C> RouteFeasible<'_, T, C> {
    /// 在本可行域内求到参考点的距离下确界和所有达值时刻。只有原域为空才返回 None。
    pub fn nearest_to(&self, reference: Point) -> Result<Option<RouteFeasibleNearest<'_, T, C>>> {
        self.nearest_to_with_cancel(reference, CancellationToken::empty())
    }

    /// @brief 原图上的全部最优分量，开界保持排除。参考点使用相同的整纳米坐标系。
    /// @post 闭包最优值未达到时仍返回见证和空解集。失败或取消时无结果。
    /// @complexity K 个切点，O(K) 时间和暂存，结果与极大分量数成正比。同步独占工作区。
    pub fn nearest_to_with_cancel(
        &self, reference: Point, cancel: CancellationToken<'_>,
    ) -> Result<Option<RouteFeasibleNearest<'_, T, C>>> {
        observe_at(cancel, ErrorStage::InputValidation)?;
        let ledger = account(self, None, cancel)?;
        run(self, reference, &ledger, cancel, || {})
    }
}

pub(super) fn account<T, C>(
    set: &RouteFeasible<'_, T, C>, answer: Option<&RouteFeasibleNearest<'_, T, C>>, cancel: CancellationToken<'_>,
) -> Result<ResourceLedger> {
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let (mut bytes, fixed) = locate::base(set.profile, Some(set), cancel)?;
    if let Some(result) = answer {
        bytes = bytes.checked_add(result.runs.allocation_bytes())
            .and_then(|v| v.checked_add(size_of::<RouteFeasibleNearest<'_, T, C>>() as u64))
            .ok_or_else(capacity_error)?;
    }
    // 两个真点先后按各自原图恢复。数值行表、定宽分支、方向及交叉乘控制均计入。
    let local = size_of::<(
        [Result<Option<RouteFeasibleNearest<'_, T, C>>>; 8], [Result<RouteOptimalInterval>; 8],
        [Result<RouteVisit>; 20], [View<'_, T>; 10], [Option<RouteTrial<ClearancePoint>>; 12],
        [RouteKnot; 20], [RoutePiece; 20], [RoutePosition; 32], [RouteParameter; 24],
        [ClearancePoint; 32], [Point; 32], [i128; 320], [usize; 256], [u64; 112],
        [CancellationToken<'_>; 36], [Error; 36], [Result<BudgetedScratch<'_, u8>>; 6],
        [Result<BudgetedScratch<'_, u32>>; 8], [LoanBuffer<'_, u64>; 4],
        [Result<BudgetedBuffer<'_, u64, Building>>; 4], [Result<BudgetedBuffer<'_, u64, Frozen>>; 6],
        [Result<PreparedResult<'_, u64>>; 6],
    )>() as u64;
    let total = [
        fixed, local, point_order::controls(), feet::controls(), shared_query_control_cost::<u64>()?,
        resource_entry_control_cost::<u8>()?, resource_entry_control_cost::<u64>()?,
        shared_result_control_cost::<u64>()?,
    ].into_iter().try_fold(0u64, |a, b| a.checked_add(b).ok_or_else(capacity_error))?;
    let controls = arc_profile::controls(entry::controls(total)?)?;
    ResourceLedger::new(bytes, controls, WORKING_SET_LIMIT, WORKING_SET_LIMIT)
}

pub(super) fn run<'a, T, C>(
    set: &'a RouteFeasible<'a, T, C>, reference: Point, ledger: &ResourceLedger,
    cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<Option<RouteFeasibleNearest<'a, T, C>>> {
    if set.is_empty() {
        ledger.seal()?;
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        return Ok(None);
    }
    let result = prepare(set, reference, ledger, cancel).and_then(|(witness, included, ready)| {
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        let runs = ready.finish_for_return().map_err(|(e, _)| e)?;
        Ok(Some(RouteFeasibleNearest { set, reference, witness, included, runs }))
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l, T, C>(
    set: &RouteFeasible<'_, T, C>, reference: Point, ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<(RouteVisit, bool, PreparedResult<'l, u64>)> {
    let profile = set.profile;
    let cells = profile.len().checked_mul(2)
        .and_then(|n| n.checked_sub(usize::from(profile.domain == RouteDomain::Travel)))
        .ok_or_else(capacity_error)?;
    // 参数次序与同向核对只用线弧基础字区。跨片距离另按需申请，不涉及单圆双线性式。
    let count = line::Exact::words()?.max(arc::Exact::words()?);
    let mut params = BudgetedScratch::try_allocate_filled(ledger, count, 0u32, cancel)
        .map_err(cancel_at(ErrorStage::ResourceAdmission))?;
    let mut order = None;
    let mut compare = |a, b| point_order::compare([a, b], reference, &mut order, ledger, cancel);
    let mut remaining = set.runs.as_slice();
    let (key, frozen) = line::optimal_route_runs(
        cells, |i| optimum_cells::trial(set, reference, i, &mut remaining, params.as_mut_slice(), cancel),
        &mut compare, ledger, cancel,
    ).map_err(cancel_at(ErrorStage::CandidateConstruction))?;
    let view = View { profile, reference, words: frozen.as_slice() };
    let (witness, included) = optimum_check::verify(
        &view, set.runs.as_slice(), key, params.as_mut_slice(), compare, cancel,
    ).map_err(cancel_at(ErrorStage::CandidateValidation))?;
    drop(order);
    drop(params);
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    Ok((witness, included, frozen.try_prepare_shared().map_err(|(e, _)| e)?))
}

impl<T, C> RouteFeasibleNearest<'_, T, C> {
    /// 回查原位置，仅真实可行且达到下确界时命中。命中位置保留传入的片号和原参数。
    pub fn locate(&self, position: RoutePosition) -> Result<Option<RouteLocation<'_, T>>> {
        self.locate_with_cancel(position, CancellationToken::empty())
    }

    /// @brief 原图定位后，核对可行性和精确距离等号。开界与域内未达位置返回 None。
    /// @post 非法位置、数值失败、取消和超预算保留原错误。输入与结果只读。
    /// @complexity O(log(K+1)) 次比较，参数查找和距离计算顺序使用受控工作区。
    pub fn locate_with_cancel(
        &self, position: RoutePosition, cancel: CancellationToken<'_>,
    ) -> Result<Option<RouteLocation<'_, T>>> {
        observe_at(cancel, ErrorStage::InputValidation)?;
        let ledger = account(self.set, Some(self), cancel)?;
        let result = locate::lookup(self.set.profile, position, &ledger, cancel, false).and_then(|hit| {
            if !self.set.includes(&hit)? { return Ok(None); }
            let order = point_order::compare(
                [hit.point, self.witness.point()], self.reference, &mut None, &ledger, cancel,
            )?;
            if order == core::cmp::Ordering::Less { return Err(rejected()); }
            Ok((order == Equal).then_some(hit))
        });
        ledger.seal()?;
        let hit = result?;
        observe_at(cancel, ErrorStage::Commit)?;
        Ok(hit)
    }
}
