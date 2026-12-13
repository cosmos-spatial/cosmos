//! 以给定的下确界见证为待证上界，从原可行段推出全部必须入选的时刻。

use super::{RouteDomain, RouteVisit, optimum_cells, optimum_view::View};
use crate::error::{observe_at, rejected, require};
use crate::segment_profile::ClearancePoint;
use core::cmp::Ordering::{self, Equal, Less};
use cosmos_foundation::{CancellationToken, ErrorStage, Result};

/// 只顺序读取已验的线性段。调用方按单元号递增访问，首尾粘合不影响单元归属。
fn member(cursor: &mut &[u64], i: usize) -> bool {
    let id = i as u64;
    while !cursor.is_empty() && cursor[1] < id { *cursor = &cursor[2..]; }
    !cursor.is_empty() && cursor[0] <= id
}

/// @brief 独立遍历原可行段，对每个真实单元核对最小值、等号原像和见证顺序。
/// @pre 原域已经签发，view.words 和 witness 未签发。比较只复用精确谓词与独占字区。
/// @post 下确界有闭包原像。没有更近的极限位置，所有且仅有可行等号时刻在冻结段内。
/// @complexity K 个切点用 O(K) 时间和常数游标，无额外分配。取消或任一反例拒绝交付。
pub(super) fn verify<T>(
    view: &View<'_, T>, domain: &[u64], witness: usize, words: &mut [u32],
    mut compare: impl FnMut(ClearancePoint, ClearancePoint) -> Result<Ordering>,
    cancel: CancellationToken<'_>,
) -> Result<(RouteVisit, bool)> {
    let check = || observe_at(cancel, ErrorStage::CandidateValidation);
    let last = view.profile.len().checked_sub(1).ok_or_else(rejected)?;
    let periodic = view.profile.get(last).ok_or_else(rejected)?.after().is_some();
    require(periodic == (view.profile.domain == RouteDomain::Loop))?;
    let end = last.checked_mul(2).and_then(|n| n.checked_add(usize::from(periodic))).ok_or_else(rejected)?;
    require(witness <= end && view.words.len() % 2 == 0)?;
    let mut prior = None;
    for run in view.words.chunks_exact(2) {
        check()?;
        require(run[0] <= run[1] && run[1] <= end as u64)?;
        if let Some(b) = prior { require(run[0] > b + 1)?; }
        prior = Some(run[1]);
    }
    // 不允许把无关图或落在普通弧之外的极值点送入真点比较。
    if witness % 2 == 1 {
        let (_, point) = optimum_cells::interior(view, witness, words, cancel)?;
        require(point.is_some())?;
    }
    let visit = view.visit(witness)?;
    let mut first = None;
    let mut limit: Option<usize> = None;
    let mut eligible = domain;
    let mut output = view.words;
    let mut equal = |p| -> Result<bool> {
        let order = compare(p, visit.point())?;
        require(order != Less)?;
        Ok(order == Equal)
    };
    for i in 0..=end {
        check()?;
        let got = member(&mut output, i);
        if !member(&mut eligible, i) {
            require(!got)?;
            continue;
        }
        if i % 2 == 0 {
            require(equal(view.visit(i)?.point())? == got)?;
            if got { first.get_or_insert(i); }
            continue;
        }
        let right = if i == end { 0 } else { i + 1 };
        let left_tie = equal(view.visit(i - 1)?.point())?;
        let right_tie = equal(view.visit(right)?.point())?;
        for (id, tie) in [(i - 1, left_tie), (right, right_tie)] {
            if tie { limit = Some(limit.map_or(id, |k| k.min(id))); }
        }
        let (flat, point) = optimum_cells::interior(view, i, words, cancel)?;
        if flat {
            require(left_tie == right_tie && got == left_tie)?;
        } else {
            let wins = match point { Some(p) => equal(p)?, None => false };
            require(got == wins)?;
            if wins {
                require(!left_tie && !right_tie)?;
                first.get_or_insert(i);
            }
        }
    }
    require(first.or(limit) == Some(witness))?;
    for i in 0..view.len() {
        check()?;
        view.interval(i)?;
    }
    Ok((visit, first.is_some()))
}
