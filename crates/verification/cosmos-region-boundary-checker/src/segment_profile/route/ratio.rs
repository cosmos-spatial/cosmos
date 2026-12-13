//! 让有理样点回到原可行分量。周期切口按原路径出发次序决定平局。

use super::{RouteDomain, RouteFeasible, RouteKnot, RouteLocation, RouteParameter, RoutePiece, RoutePosition};
use super::{codec, locate};
use crate::arc_profile::{self, ArcClearanceParameter};
use crate::error::{capacity_error, observe_at, rejected, require};
use crate::region_boolean::WORKING_SET_LIMIT;
use crate::segment_profile::{ClearanceParameter, feasible::{FeasibleInterval, ratio}};
use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_region_boundary::arc_profile::CircularSource;
use cosmos_runtime::ResourceLedger;

fn invalid(index: Option<u64>) -> Error {
    Error { code: ErrorCode::ContractMismatch, stage: Some(ErrorStage::InputValidation), input_index: index }
}

pub(super) fn validate(index: usize, len: usize, limit: u32) -> Result<()> {
    if limit == 0 { return Err(invalid(None)); }
    if index >= len {
        return Err(invalid(Some(u64::try_from(index).map_err(|_| capacity_error())?)));
    }
    Ok(())
}

impl<T, C> RouteFeasible<'_, T, C> {
    /// 在指定分量中取分母最小的有理位置，平局按原片和局部行程次序取最早。
    pub fn simplest_ratio(&self, index: usize, max_denominator: u32) -> Result<Option<RouteLocation<'_, T>>> {
        self.simplest_ratio_with_cancel(index, max_denominator, CancellationToken::empty())
    }

    /// @brief 用公共上限寻找一个可精确回查的有理见证，接头按出发片的零参数。
    /// @pre index 是 get 的有效分量号，分母上限为正。圆图使用图内半角正切，不按弧长等分。
    /// @post None 只表示分量内没有满足上限的有理位置。实际返回位置保留有理原式。
    /// 原序从首片出发，跨切口时同分母优先靠近原序起点的位置。失败或取消不交付样点。
    /// @complexity K 个切点、上限 M，O(log(M+1)+log(K+1)) 次比较，独占定容数值暂存。
    pub fn simplest_ratio_with_cancel(
        &self, index: usize, max_denominator: u32, cancel: CancellationToken<'_>,
    ) -> Result<Option<RouteLocation<'_, T>>> {
        observe_at(cancel, ErrorStage::InputValidation)?;
        validate(index, self.len(), max_denominator)?;
        observe_at(cancel, ErrorStage::ResourceAdmission)?;
        let ledger = budget(self, cancel)?;
        run(self, index, max_denominator, &ledger, cancel, || {})
    }
}

fn budget<T, C>(set: &RouteFeasible<'_, T, C>, cancel: CancellationToken<'_>) -> Result<ResourceLedger> {
    let (bytes, base) = locate::base(set.profile, Some(set), cancel)?;
    ResourceLedger::new(bytes, controls::<T>(base)?, WORKING_SET_LIMIT, WORKING_SET_LIMIT)
}

pub(super) fn controls<T>(base: u64) -> Result<u64> {
    // 在圆片上排除分母 1 后，可转到后继直段的出发点，反向亦然。两类控制均纳入本账。
    let local = size_of::<(
        [Result<Option<RouteLocation<'_, T>>>; 8], [RoutePosition; 20], [RouteParameter; 24],
        [RoutePiece; 12], [RouteKnot; 10], [usize; 80], [Error; 16], [CancellationToken<'_>; 20],
    )>() as u64;
    [base, local, ratio::controls::<ClearanceParameter>()?, ratio::controls::<ArcClearanceParameter>()?]
        .into_iter().try_fold(0u64, |a, b| a.checked_add(b).ok_or_else(capacity_error))
}

fn run<'m, T, C>(
    set: &'m RouteFeasible<'m, T, C>, index: usize, limit: u32, ledger: &ResourceLedger,
    cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<Option<RouteLocation<'m, T>>> {
    let result = (|| {
        let [start, end] = bounds(set.runs.as_slice(), index)?;
        let Some(pos) = choose(set, start, end, limit, ledger, cancel)? else { return Ok(None); };
        Ok(Some(confirm(set, [start, end], pos, ledger, cancel)?))
    })();
    ledger.seal()?;
    let sample = result?;
    before_commit();
    observe_at(cancel, ErrorStage::Commit)?;
    Ok(sample)
}

pub(super) fn bounds(words: &[u64], index: usize) -> Result<[usize; 2]> {
    // 首尾粘合时，分量 0 的第一条线性真段含原出发点 0/1，无需访问末段。
    let offset = index.checked_mul(2).ok_or_else(capacity_error)?;
    let Some(&[a, b, ..]) = words.get(offset..) else { return Err(rejected()); };
    Ok([usize::try_from(a).map_err(|_| rejected())?, usize::try_from(b).map_err(|_| rejected())?])
}

pub(super) fn confirm<'m, T, C>(
    set: &'m RouteFeasible<'m, T, C>, [first, last]: [usize; 2], pos: RoutePosition, ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<RouteLocation<'m, T>> {
    let hit = locate::lookup(set.profile, pos, ledger, cancel, true)?;
    let cell = hit.group.checked_mul(2).and_then(|n| n.checked_add(usize::from(!hit.event)))
        .ok_or_else(capacity_error)?;
    require((first..=last).contains(&cell) && set.contains_cell(cell))?;
    Ok(hit)
}

fn tail(piece: RoutePiece) -> Result<RouteParameter> {
    let source = match piece {
        RoutePiece::Line(_) => return Ok(RouteParameter::Line(ClearanceParameter::from_ratio(1, 1)?)),
        RoutePiece::Arc(arc) => CircularSource::Arc(arc),
        RoutePiece::Circle(circle) => CircularSource::Traversal(circle),
    };
    Ok(RouteParameter::Circular(arc_profile::endpoints(source)?[1]))
}

/// 同片时直接求已验区间。跨片时后片零参数一定在当前真段内，因此只需排除更早的整数参数。
pub(super) fn choose<T, C>(
    set: &RouteFeasible<'_, T, C>, a: usize, b: usize, limit: u32, ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<Option<RoutePosition>> {
    let map = set.profile;
    let lower = map.get(a / 2).ok_or_else(rejected)?.position();
    let j = b.div_ceil(2);
    let upper = if j == map.len() {
        require(map.domain == RouteDomain::Loop && b % 2 == 1)?;
        map.get(0).and_then(|k| k.incoming()).ok_or_else(rejected)?
    } else {
        let end = map.get(j).ok_or_else(rejected)?;
        if b % 2 == 0 { end.position() } else { end.incoming().unwrap_or(end.position()) }
    };
    require(lower.piece <= upper.piece)?;
    let first = (lower.parameter, a % 2 == 0);
    if lower.piece == upper.piece {
        let last = (upper.parameter, b % 2 == 0);
        return Ok(within(first, last, limit, ledger, cancel)?.map(|parameter| {
            RoutePosition { piece: lower.piece, parameter }
        }));
    }
    let current = *map.pieces().get(lower.piece as usize).ok_or_else(rejected)?;
    // 片尾不计入本片，短弧尾即便为简单分数也由下一片的 0/1 代表。
    if let Some(parameter) = within(first, (tail(current)?, false), 1, ledger, cancel)? {
        return Ok(Some(RoutePosition { piece: lower.piece, parameter }));
    }
    let next = lower.piece.checked_add(1).ok_or_else(capacity_error)?;
    let source = *map.pieces().get(next as usize).ok_or_else(rejected)?;
    Ok(Some(RoutePosition { piece: next, parameter: codec::zero(source) }))
}

pub(super) fn within(
    (lo, left): (RouteParameter, bool), (hi, right): (RouteParameter, bool), limit: u32,
    ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Option<RouteParameter>> {
    let m = u64::from(limit);
    match (lo, hi) {
        (RouteParameter::Line(a), RouteParameter::Line(b)) => {
            let range = FeasibleInterval::clipped((a, left), (b, right));
            Ok(ratio::solve(range, m, ledger, cancel)?.map(RouteParameter::Line))
        }
        (RouteParameter::Circular(a), RouteParameter::Circular(b)) => {
            let range = FeasibleInterval::clipped((a, left), (b, right));
            Ok(ratio::solve(range, m, ledger, cancel)?.map(RouteParameter::Circular))
        }
        _ => Err(rejected()),
    }
}

#[cfg(test)]
#[path = "ratio_tests.rs"]
mod tests;
