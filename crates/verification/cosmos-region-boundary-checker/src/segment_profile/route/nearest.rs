//! 固定参考点，反向比较各闭支撑，再从获胜原号恢复全部原行程。
use super::{RouteDomain, RouteNearest, RouteNearestInterval, RoutePiece, RouteVisit};
use super::{collect, nearest_check, visit::View};
use crate::error::{cancel_at, capacity_error, observe_at, require};
use crate::segment_profile::{ClearanceParameter, ClearancePoint, ClearanceSupport, map::nearest};
use core::mem::{size_of, size_of_val};
use cosmos_foundation::{CancellationToken, Error, ErrorStage, Result};
use cosmos_memory::{Building, Frozen, LoanBuffer};
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::segment_profile::nearest_route_runs;
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, PreparedResult, ResourceLedger};
use super::collect::support;

/// @brief 在同一受控账目中计算闭支撑最小距离的所有原片，保留它们的完整时刻原像。
/// @pre reference 与路径在同一 P0 坐标系。outer 包含门面控制及按值结果。
/// @post 返回借用原片的所有极大闭分量。比较失败、输入错误、预算或取消不交付。
/// @complexity N 片，O(N) 次分类及比较与 O(N) 临时空间，无片对排序，同步独占。
pub fn publish_route_nearest_to<'a>(
    pieces: &'a [RoutePiece], domain: RouteDomain, reference: Point, cancel: CancellationToken<'_>, outer: u64,
) -> Result<RouteNearest<'a>> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let ledger = fixed(reference)?.ledger_for(controls(outer)?, size_of_val(pieces), cancel)?;
    run(pieces, domain, reference, &ledger, cancel, || {})
}

fn fixed(reference: Point) -> Result<ClearancePoint> {
    Ok(ClearancePoint::on_segment([reference; 2], ClearanceParameter::from_ratio(0, 1)?))
}

pub(super) fn controls(outer: u64) -> Result<u64> {
    // 排名和经过归并顺序执行。排名字区由原点查询入口计入，支撑表在原像核对前保持绑定。
    let local = size_of::<(
        [Result<BudgetedScratch<'_, ClearanceSupport>>; 4], [Result<BudgetedScratch<'_, u8>>; 5],
        [Result<BudgetedBuffer<'_, u64, Building>>; 4], [Result<BudgetedBuffer<'_, u64, Frozen>>; 6],
        [LoanBuffer<'_, u64>; 4], [Result<PreparedResult<'_, u64>>; 4],
        [Result<RouteNearest<'_>>; 7], [Result<RouteNearestInterval>; 8], [Result<RouteVisit>; 14],
        [RoutePiece; 24], [ClearancePoint; 12], [View<'_>; 12], [ClearanceSupport; 18],
        [RouteDomain; 12], [Point; 32], [usize; 180], [u64; 80], [i128; 160],
        [CancellationToken<'_>; 24], [Error; 24],
    )>() as u64;
    nearest::controls()?.checked_add(local).and_then(|n| n.checked_add(outer)).ok_or_else(capacity_error)
}

pub(super) fn run<'a>(
    pieces: &'a [RoutePiece], domain: RouteDomain, reference: Point,
    ledger: &ResourceLedger, cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<RouteNearest<'a>> {
    let result = prepare(pieces, domain, reference, ledger, cancel).and_then(|ready| {
        before_commit();
        observe_at(cancel, ErrorStage::Commit)?;
        let runs = ready.finish_for_return().map_err(|(error, _)| error)?;
        Ok(RouteNearest { pieces, domain, reference, runs })
    });
    if result.is_err() { ledger.seal()?; }
    result
}

fn prepare<'l>(
    pieces: &[RoutePiece], domain: RouteDomain, reference: Point,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<PreparedResult<'l, u64>> {
    collect::validate_path(pieces, domain, cancel)?;
    let count = u32::try_from(pieces.len()).map_err(|_| capacity_error())?;
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let mut targets = BudgetedScratch::try_allocate(ledger, pieces.len())?;
    for &piece in pieces {
        observe_at(cancel, ErrorStage::CandidateConstruction)?;
        targets.push(support(piece))?;
    }
    let targets = targets;
    require(targets.as_slice().len() == pieces.len())?;
    let winners = nearest::verified(fixed(reference)?, targets.as_slice(), count, ledger, cancel)?;
    let stage = ErrorStage::CandidateConstruction;
    observe_at(cancel, stage)?;
    let frozen = nearest_route_runs(
        targets.as_slice(), reference, winners.as_slice(), domain == RouteDomain::Loop, ledger, cancel,
    ).map_err(cancel_at(stage))?;
    let view = View { pieces, domain, reference, words: frozen.as_slice() };
    nearest_check::verify(view, winners.as_slice(), cancel)?;
    drop(winners);
    drop(targets);
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    frozen.try_prepare_shared().map_err(|(error, _)| error)
}
