//! 同一原始切点可以有两份局部身份。二分只选择代表，不能改写查询本身。

use super::{RouteClearanceProfile, RouteDomain, RouteFeasible, RouteKnot, RouteLocation};
use super::{RouteParameter, RoutePiece, RoutePosition, query};
use crate::arc_profile;
use crate::error::{cancel_at, capacity_error, observe_at, rejected, require};
use crate::region_boolean::WORKING_SET_LIMIT;
use crate::segment_profile::{ClearanceParameter, ClearancePoint, entry, map::Coordinate};
use core::cmp::Ordering::{self, Equal, Greater, Less};
use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_memory::shared_query_control_cost;
use cosmos_region_boundary::{arc_profile::CircularSource, clearance_location};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

impl<T> RouteClearanceProfile<'_, T> {
    /// 用原片号及局部参数查询经过。接头两种来参返回同一组、各自原式。
    pub fn locate(&self, position: RoutePosition) -> Result<RouteLocation<'_, T>> {
        self.locate_with_cancel(position, CancellationToken::empty())
    }

    /// @brief 查询切点或其后开区间，保留原片公式及坐标。
    /// @pre 参数以接收者的原片解释。片号、参数类型或真实域不符均返回输入错误。
    /// @post 位置借用原图，点可独立保存。检查、资源、数值或取消失败均不交付。
    /// @complexity K 组，O(log(K+1)) 次精确比较。同步只读，独占一次受控暂存。
    pub fn locate_with_cancel(
        &self, position: RoutePosition, cancel: CancellationToken<'_>,
    ) -> Result<RouteLocation<'_, T>> {
        locate::<T, crate::segment_profile::ClearanceCondition>(self, None, position, cancel)?.ok_or_else(rejected)
    }
}

impl<T, C> RouteFeasible<'_, T, C> {
    /// 定位可行经过。域内不满足条件时返回 None，即使空集也核对输入。
    pub fn locate(&self, position: RoutePosition) -> Result<Option<RouteLocation<'_, T>>> {
        self.locate_with_cancel(position, CancellationToken::empty())
    }

    /// 与原图定位共用一份工作区。按已核验条件读取原单元，O(log(K+1)) 次比较。
    /// 结果借用当前可行域。无共享写入，提交前取消不返回部分结果。
    pub fn locate_with_cancel(
        &self, position: RoutePosition, cancel: CancellationToken<'_>,
    ) -> Result<Option<RouteLocation<'_, T>>> {
        locate(self.profile, Some(self), position, cancel)
    }
}

fn locate<'m, T, C>(
    profile: &'m RouteClearanceProfile<'m, T>, feasible: Option<&'m RouteFeasible<'m, T, C>>,
    position: RoutePosition, cancel: CancellationToken<'_>,
) -> Result<Option<RouteLocation<'m, T>>> {
    observe_at(cancel, ErrorStage::InputValidation)?;
    let (memory, fixed) = base(profile, feasible, cancel)?;
    let fixed = match position.parameter {
        RouteParameter::Line(_) => entry::controls(fixed)?,
        RouteParameter::Circular(_) => arc_profile::controls(fixed)?,
    };
    observe_at(cancel, ErrorStage::ResourceAdmission)?;
    let ledger = ResourceLedger::new(memory, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
    let result = lookup(profile, position, &ledger, cancel, false);
    ledger.seal()?;
    let hit = result?;
    let allowed = match feasible { Some(set) => set.includes(&hit)?, None => true };
    observe_at(cancel, ErrorStage::Commit)?;
    Ok(allowed.then_some(hit))
}

/// 取样与普通定位共用原图、真段和共享读取的计量。各自按参数种类追加运算控制。
pub(super) fn base<T, C>(
    profile: &RouteClearanceProfile<'_, T>, feasible: Option<&RouteFeasible<'_, T, C>>,
    cancel: CancellationToken<'_>,
) -> Result<(u64, u64)> {
    let mut memory = query::borrowed(profile, cancel)?;
    let mut fixed = size_of::<(
        [Result<Option<RouteLocation<'_, T>>>; 8], [RouteKnot; 14], [RoutePosition; 24],
        [RoutePiece; 12], [ClearancePoint; 8], [Error; 20], [CancellationToken<'_>; 20],
        [usize; 96], [&RouteClearanceProfile<'_, T>; 14], [Option<&RouteFeasible<'_, T, C>>; 8],
    )>() as u64;
    let shared = shared_query_control_cost::<u64>()?;
    if let Some(set) = feasible {
        memory = memory.checked_add(set.runs.allocation_bytes())
            .and_then(|n| n.checked_add(set.borrowed_rule_bytes as u64))
            .and_then(|n| n.checked_add(size_of::<RouteFeasible<'_, T, C>>() as u64)).ok_or_else(capacity_error)?;
        fixed = fixed.checked_add(shared).ok_or_else(capacity_error)?;
    }
    fixed = fixed.checked_add(shared).ok_or_else(capacity_error)?;
    Ok((memory, fixed))
}

/// 普通查询允许到达侧来参。选取原序见证时须额外核对切点的出发身份。
pub(super) fn lookup<'m, T>(
    profile: &'m RouteClearanceProfile<'m, T>, pos: RoutePosition, ledger: &ResourceLedger,
    cancel: CancellationToken<'_>, principal: bool,
) -> Result<RouteLocation<'m, T>> {
    let len = match pos.parameter {
        RouteParameter::Line(_) => ClearanceParameter::words()?,
        RouteParameter::Circular(_) => arc_profile::ArcClearanceParameter::words()?,
    };
    let bad = || Error {
        code: ErrorCode::ContractMismatch, stage: Some(ErrorStage::InputValidation),
        input_index: Some(u64::from(pos.piece)),
    };
    let piece = *profile.pieces.get(pos.piece as usize).ok_or_else(bad)?;
    let mut space = BudgetedScratch::try_allocate_filled(ledger, len, 0u32, cancel)
        .map_err(cancel_at(ErrorStage::ResourceAdmission))?;
    let words = space.as_mut_slice();
    let input = ErrorStage::InputValidation;
    observe_at(cancel, input)?;
    let point = match (piece, pos.parameter) {
        (RoutePiece::Line(path), RouteParameter::Line(t)) => {
            let lo = ClearanceParameter::from_ratio(0, 1)?;
            let hi = ClearanceParameter::from_ratio(1, 1)?;
            if t.compare_in(lo, words, cancel).map_err(cancel_at(input))? == Less
                || t.compare_in(hi, words, cancel).map_err(cancel_at(input))? == Greater {
                return Err(bad());
            }
            ClearancePoint::on_segment(path, t)
        }
        (_, RouteParameter::Circular(t)) => {
            let source = match piece {
                RoutePiece::Arc(arc) => CircularSource::Arc(arc),
                RoutePiece::Circle(circle) => CircularSource::Traversal(circle),
                _ => return Err(bad()),
            };
            let [lo, hi] = arc_profile::endpoints(source)?;
            if t.compare_in(lo, words, cancel).map_err(cancel_at(input))? == Less
                || t.compare_in(hi, words, cancel).map_err(cancel_at(input))? == Greater {
                return Err(bad());
            }
            ClearancePoint::on_circular(source, t)
        }
        _ => return Err(bad()),
    };
    let n = profile.len();
    let groups = n.checked_add(usize::from(profile.domain == RouteDomain::Loop)).ok_or_else(capacity_error)?;
    let stage = ErrorStage::CandidateConstruction;
    observe_at(cancel, stage)?;
    let (candidate, event) = clearance_location::locate(groups, |j| {
        // 虚末行只取到达身份，首行只取出发身份。中间接头用与原片相同的那侧。
        let representative = if j == n {
            profile.get(0).and_then(|k| k.incoming()).ok_or_else(rejected)?
        } else {
            let k = profile.get(j).ok_or_else(rejected)?;
            k.incoming().filter(|p| j > 0 && p.piece == pos.piece).unwrap_or(k.position())
        };
        match representative.piece.cmp(&pos.piece) {
            Equal => compare(representative, pos, words, cancel),
            order => Ok(order),
        }
    }, cancel).map_err(cancel_at(stage))?;
    observe_at(cancel, ErrorStage::CandidateValidation)?;
    let (group, relation) = verify(profile, pos, candidate, event, words, cancel)
        .map_err(cancel_at(ErrorStage::CandidateValidation))?;
    if principal && event {
        let canonical = profile.get(group).ok_or_else(rejected)?.position();
        require(compare(canonical, pos, words, cancel)
            .map_err(cancel_at(ErrorStage::CandidateValidation))? == Equal)?;
    }
    Ok(RouteLocation { profile, position: pos, group, event, relation, point })
}

pub(super) fn compare(
    a: RoutePosition, b: RoutePosition, words: &mut [u32], cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    require(a.piece == b.piece)?;
    match (a.parameter, b.parameter) {
        (RouteParameter::Line(x), RouteParameter::Line(y)) => x.compare_in(y, words, cancel),
        (RouteParameter::Circular(x), RouteParameter::Circular(y)) => x.compare_in(y, words, cancel),
        _ => Err(rejected()),
    }
}

/// 事件必须精确命中一份原身份，开区间则必须由同片两个端点严格夹住。
/// 只核对相邻证据，不依赖生成端如何为接头选择二分代表。
pub(super) fn verify<T>(
    profile: &RouteClearanceProfile<'_, T>, pos: RoutePosition, index: usize, event: bool,
    words: &mut [u32], cancel: CancellationToken<'_>,
) -> Result<(usize, Ordering)> {
    let n = profile.len();
    let periodic = profile.domain == RouteDomain::Loop;
    let group = if index == n && periodic && event { 0 } else { index };
    let left = profile.get(group).ok_or_else(rejected)?;
    if event {
        // 闭环切口的两个查找端不可互换，交付时才按原经过归一。
        let outgoing = (index < n).then_some(left.position());
        let incoming = left.incoming().filter(|_| index > 0);
        for p in [outgoing, incoming].into_iter().flatten() {
            if p.piece == pos.piece && compare(p, pos, words, cancel)? == Equal {
                return Ok((group, left.at()));
            }
        }
        return Err(rejected());
    }
    let next = index.checked_add(1).ok_or_else(rejected)?;
    let right = profile.get(if periodic && next == n { 0 } else { next }).ok_or_else(rejected)?;
    require(compare(left.position(), pos, words, cancel)? == Less)?;
    require(compare(right.incoming().unwrap_or(right.position()), pos, words, cancel)? == Greater)?;
    Ok((group, left.after().ok_or_else(rejected)?))
}
