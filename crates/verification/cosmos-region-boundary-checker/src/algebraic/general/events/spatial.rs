use super::{Fragments, Geometry, Point};
use crate::algebraic::general::buffer::filled;
use crate::error::{capacity_error, observe};
use cosmos_foundation::Result;
use cosmos_intersection::{try_sort, visit_ranked_closed_boxes};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::cmp::Ordering;

pub(super) fn visit_boxes(
    g: &mut Geometry<'_, '_>, fragments: &Fragments<'_>, ledger: &ResourceLedger,
    mut emit: impl FnMut(&mut Geometry<'_, '_>, usize, usize) -> Result<()>,
) -> Result<()> {
    let cancel = g.eval.cancel;
    let pieces = fragments.pieces.as_slice();
    let mut boxes = BudgetedScratch::try_allocate(ledger, pieces.len())?;
    for piece in pieces {
        observe(cancel)?;
        boxes.push(bounds(g,piece.endpoints)?)?;
    }
    visit_closed_bounds(g,boxes.as_slice(),ledger,|g,a,b| emit(g,a,b))
}

pub(in crate::algebraic::general) fn bounds(g:&mut Geometry<'_, '_>,[a,b]:[Point;2]) -> Result<[Point;2]> {
    let mut lower = a;
    let mut upper = b;
    for axis in 0..2 {
        if g.cmp(a[axis],b[axis])?==Ordering::Greater {
            lower[axis]=b[axis];
            upper[axis]=a[axis];
        }
    }
    Ok([lower,upper])
}

pub(in crate::algebraic::general) fn visit_closed_bounds(
    g: &mut Geometry<'_, '_>, pairs: &[[Point; 2]], ledger: &ResourceLedger,
    mut emit: impl FnMut(&mut Geometry<'_, '_>,usize,usize) -> Result<()>,
) -> Result<()> {
    let cancel = g.eval.cancel;
    let count = pairs.len().checked_mul(2).ok_or_else(capacity_error)?;
    if count == 0 { return Ok(()); }
    let nodes = count.checked_next_power_of_two().and_then(|n| n.checked_mul(2)).ok_or_else(capacity_error)?;
    let mut orders = BudgetedScratch::try_allocate(ledger, count.checked_mul(2).ok_or_else(capacity_error)?)?;
    for _ in 0..2 {
        for index in 0..count {
            observe(cancel)?;
            orders.push(index)?;
        }
    }
    let orders = orders.as_mut_slice().split_at_mut(count);
    for (axis, events) in [(0,&mut *orders.0),(1,&mut *orders.1)] {
        try_sort(events, |&a,&b| {
            let cmp = g.cmp(pairs[a/2][a%2][axis], pairs[b/2][b%2][axis])?;
            Ok(cmp.then_with(|| (a%2).cmp(&(b%2))).then_with(|| a.cmp(&b)))
        })?;
    }
    let [x,y] = [orders.0,orders.1];
    let mut y_ranks = filled(ledger, count, 0usize, cancel)?;
    for (index, end) in y.iter().copied().enumerate() {
        observe(cancel)?;
        y_ranks.as_mut_slice()[end] = index + 1;
    }
    let mut tree = filled(ledger, nodes, 0usize, cancel)?;
    let ranks = y_ranks.as_slice();
    visit_ranked_closed_boxes([y,x], |id| [ranks[id*2],ranks[id*2+1]], tree.as_mut_slice(), cancel,
        |_,[a,b]| emit(g,a,b))?;
    Ok(())
}
