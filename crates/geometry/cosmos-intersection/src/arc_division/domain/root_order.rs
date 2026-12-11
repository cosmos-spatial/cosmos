//! 有限轴根的可失败精确排序与平方值比较。

use super::super::{invariant, short};
use crate::{
    overlap_preflight::{bits, observe},
    segment_workspace::comparison,
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{QuadraticComparisonCapacity, QuadraticRef, RadicalRef, compare_bound_radical};
use cosmos_polynomial::{RootCandidate, Roots};
use core::cmp::Ordering;

pub(super) struct RootOrder<'a, 'c> {
    pub buffer: &'a mut [u32],
    pub capacity: &'c QuadraticComparisonCapacity,
    pub cancel: CancellationToken<'c>,
}

impl RootOrder<'_, '_> {
    pub(super) fn cmp(
        &mut self,
        left: &RootCandidate<'_>,
        right: &RootCandidate<'_>,
    ) -> Result<Ordering> {
        observe(self.cancel)?;
        let max = self.capacity.input_max_bits();
        if self.buffer.len() < self.capacity.amplitude_layout().capacity()
            || [left, right].into_iter().any(|point| {
                bits(&point.center) > max || point.radicand.as_ref().is_some_and(|r| bits(r) > max)
            })
        {
            return Err(short());
        }
        let lr = QuadraticRef::rational(&left.center);
        let rr = QuadraticRef::rational(&right.center);
        let left = match (&left.radicand, left.branch) {
            (None, None) => RadicalRef::from(&lr),
            (Some(radical), Some(branch)) => RadicalRef::new(&left.center, branch, radical)?,
            _ => return Err(invariant()),
        };
        let right = match (&right.radicand, right.branch) {
            (None, None) => RadicalRef::from(&rr),
            (Some(radical), Some(branch)) => RadicalRef::new(&right.center, branch, radical)?,
            _ => return Err(invariant()),
        };
        compare_bound_radical(
            left,
            right,
            comparison(self.buffer, self.capacity),
            self.capacity,
            self.cancel,
        )
    }
}

/// 在调用方初始化索引区排序，保留只读根和身份位置。堆降层避免递归和额外存储。
/// @complexity O(n log n) 次精确比较，n 为 Y 根数；取消或算术失败即时中止。
pub(super) fn sorted<'a>(
    roots: &Roots<'_>,
    index: &'a mut [usize],
    order: &mut RootOrder<'_, '_>,
) -> Result<&'a mut [usize]> {
    let index = index.get_mut(..roots.len()).ok_or_else(short)?;
    for (i, entry) in index.iter_mut().enumerate() {
        observe(order.cancel)?;
        *entry = i;
    }
    for i in (0..index.len() / 2).rev() {
        sift(index, i, roots, order)?;
    }
    for end in (1..index.len()).rev() {
        index.swap(0, end);
        sift(&mut index[..end], 0, roots, order)?;
    }
    for entries in index.windows(2) {
        if compare_indices(entries[0], entries[1], roots, order)? != Ordering::Less {
            return Err(invariant());
        }
    }
    Ok(index)
}

fn sift(
    index: &mut [usize],
    mut parent: usize,
    roots: &Roots<'_>,
    order: &mut RootOrder<'_, '_>,
) -> Result<()> {
    while parent < index.len() / 2 {
        let mut child = 2 * parent + 1;
        if child + 1 < index.len()
            && compare_indices(index[child], index[child + 1], roots, order)? == Ordering::Less
        {
            child += 1;
        }
        if compare_indices(index[parent], index[child], roots, order)? != Ordering::Less {
            break;
        }
        index.swap(parent, child);
        parent = child;
    }
    Ok(())
}

fn compare_indices(
    a: usize,
    b: usize,
    roots: &Roots<'_>,
    order: &mut RootOrder<'_, '_>,
) -> Result<Ordering> {
    order.cmp(&roots.get(a, order.cancel)?, &roots.get(b, order.cancel)?)
}
