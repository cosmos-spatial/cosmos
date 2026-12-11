use super::{bounds::Separation, compare::Keys, seek, super::payload::Payload};
use crate::error::{capacity_error, observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::cmp::Ordering;

#[derive(Clone, Copy)]
pub(in crate::publication) struct Origin {
    pub(in crate::publication) side: usize,
    pub(in crate::publication) index: usize,
}

/// 将两源的点、边和游走顺序保持为结果的单调子序列。
pub(in crate::publication) struct Directory<'l> {
    pub(in crate::publication) points: Merge<'l>,
    pub(in crate::publication) edges: Merge<'l>,
    pub(in crate::publication) walks: Merge<'l>,
}

impl<'l> Directory<'l> {
    /// @brief 合并已发布的点、边和游走全序，形成三层双向号表。
    /// @pre 两份原规范目录已证材料分离，跨侧精确点键不会相等。
    /// @complexity N 为点、边、游走总数，O(N) 次顺序归并与精确键比较，O(N) 号槽。
    pub(super) fn new(
        certified: &Separation<'_>, keys: &mut Keys<'_, '_>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        Self::build(certified.sources(), keys, ledger, cancel, false)
    }

    /// @pre 调用者持有一对闭材料严格分离的真实冻结来源，允许各自含孔。
    pub(in crate::publication) fn from_disjoint(
        sources: &[Payload<'_>; 2], keys: &mut Keys<'_, '_>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        Self::build(sources, keys, ledger, cancel, true)
    }

    fn build(
        sources: &[Payload<'_>; 2], keys: &mut Keys<'_, '_>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
        seek_points: bool,
    ) -> Result<Self> {
        let [a, b] = sources;
        let points = Merge::build([a.shape.points, b.shape.points], ledger, cancel, seek_points, |i, j| {
            keys.points(a.point(i)?, b.point(j)?)
        })?;
        let edges = Merge::new([a.shape.edges, b.shape.edges], ledger, cancel, |i, j| {
            let [a, b] = [a.edge(i)?, b.edge(j)?];
            let endpoints = [remap_endpoints(&points, 0, a.endpoints)?, remap_endpoints(&points, 1, b.endpoints)?];
            keys.edges([&a, &b], endpoints)
        })?;
        let walks = Merge::new([a.shape.walks, b.shape.walks], ledger, cancel, |i, j| {
            let first = |source: &Payload<'_>, side, id| {
                let start = source.walk(id)?.edge(0).ok_or_else(rejected)?;
                edges.number(Origin { side, index: start })
            };
            Ok(first(a, 0, i)?.cmp(&first(b, 1, j)?))
        })?;
        Ok(Self { points, edges, walks })
    }
}

pub(in crate::publication) fn remap_endpoints(points: &Merge<'_>, side: usize, [a, b]: [usize; 2]) -> Result<[usize; 2]> {
    Ok([points.number(Origin { side, index: a })?, points.number(Origin { side, index: b })?])
}

pub(in crate::publication) struct Merge<'l> {
    order: BudgetedScratch<'l, Origin>,
    inverse: BudgetedScratch<'l, u32>,
    lengths: [usize; 2],
}

impl<'l> Merge<'l> {
    pub(in crate::publication) fn new(
        lengths: [usize; 2], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
        compare: impl FnMut(usize, usize) -> Result<Ordering>,
    ) -> Result<Self> {
        Self::build(lengths, ledger, cancel, false, compare)
    }

    fn build(
        lengths: [usize; 2], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>, prefer_seek: bool,
        mut compare: impl FnMut(usize, usize) -> Result<Ordering>,
    ) -> Result<Self> {
        let count = lengths[0].checked_add(lengths[1]).ok_or_else(capacity_error)?;
        let mut order = BudgetedScratch::try_allocate(ledger, count)?;
        let mut inverse = BudgetedScratch::try_allocate_filled(ledger, count, 0, cancel)?;
        let mut emit = |side, index| {
            let stable = order.as_slice().len();
            let slot = if side == 0 { index } else { lengths[0] + index };
            inverse.as_mut_slice()[slot] = u32::try_from(stable).map_err(|_| capacity_error())?;
            order.push(Origin { side, index })
        };
        let seek_side = if prefer_seek { seek::large_role(lengths) } else { None };
        if let Some(large) = seek_side {
            seek::visit(lengths, large, cancel, &mut compare, &mut emit)?;
        } else {
            let mut next = [0; 2];
            for _ in 0..count {
                observe(cancel)?;
                let side = if next[0] == lengths[0] {
                    1
                } else if next[1] == lengths[1] {
                    0
                } else {
                    let order = compare(next[0], next[1])?;
                    require(order != Ordering::Equal)?;
                    usize::from(order == Ordering::Greater)
                };
                emit(side, next[side])?;
                next[side] += 1;
            }
            require(next == lengths)?;
        }
        require(order.as_slice().len() == count)?;
        Ok(Self { order, inverse, lengths })
    }

    pub(in crate::publication) fn origins(&self) -> &[Origin] { self.order.as_slice() }

    pub(in crate::publication) fn number(&self, Origin { side, index }: Origin) -> Result<usize> {
        let length = *self.lengths.get(side).ok_or_else(rejected)?;
        require(index < length)?;
        let slot = if side == 0 { index } else { self.lengths[0] + index };
        Ok(self.inverse.as_slice()[slot] as usize)
    }
}

#[cfg(test)]
#[path = "directory_tests.rs"]
mod tests;
