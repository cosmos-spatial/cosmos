use super::batch::{Coefficients, Height, Query, Span, lower_bound};
use crate::error::{capacity_error, observe};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{HorizontalWorkspace, try_sort};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::cmp::Ordering::{Equal, Less};

#[derive(Clone, Copy)]
pub(super) struct Entry {
    node: usize,
    span: usize,
}

/// @brief 逐层复用离散二叉覆盖。每支在一层至多写入两个最大完整节点。
/// @pre 活跃支闭包覆盖其节点的全部查询高度。两个原片开段没有相交，也没有重叠。
/// @post 每个查询与各覆盖节点中严格在左的支数作奇偶合成，相等写边界位。
/// @complexity 令 U 为不同查询高度数，M 为查询出现数，E 为支数。每层至多 2E 个记录排次序，
/// 查询至多 M 次二分，整体 O((E+M)(1+log U)log(E+M+1)) 次比较，索引 O(E+M)。
pub(super) fn apply(queries: &mut [Query], heights: &[Height], spans: &[Span], sources: &[Coefficients<'_>], ledger: &ResourceLedger,
    ws: &mut HorizontalWorkspace<'_, '_>, cancel: CancellationToken<'_>) -> Result<()>
{
    if spans.is_empty() { return Ok(()); }
    let capacity = spans.len().checked_mul(2).ok_or_else(capacity_error)?;
    let mut storage = BudgetedScratch::try_allocate(ledger, capacity)?;
    for _ in 0..capacity {
        observe(cancel)?;
        storage.push(Entry { node: 0, span: 0 })?;
    }
    let entries = storage.as_mut_slice();
    let mut width = 1;
    while width <= heights.len() {
        observe(cancel)?;
        let count = fill_level(entries, spans, width, cancel)?;
        let rows = &mut entries[..count];
        let resolved = |i: usize| { let span = &spans[i]; (&sources[span.source], span.side) };
        try_sort(rows, |a, b| {
            observe(cancel)?;
            let order = a.node.cmp(&b.node);
            if order != Equal { return Ok(order); }
            let first = a.node * width;
            let last = first + width - 1;
            // 两端不同的节点在两者之间选精确有理中点。支的开区间次序固定，
            // 连续性保证两侧闭端非降。共高节点按该高度排，允许真实相等。
            let height = i64::from(heights[first].y) + i64::from(heights[last].y);
            ws.sections_cmp(resolved(a.span), resolved(b.span), height)
        })?;
        for group in rows.chunk_by(|a, b| a.node == b.node) {
            let start = group[0].node * width;
            let first = heights[start].first;
            let stop = heights.get(start + width).map_or(queries.len(), |height| height.first);
            for query in &mut queries[first..stop] {
                observe(cancel)?;
                if query.boundary { continue; }
                let left = lower_bound(group, |entry| {
                    Ok(ws.section_cmp_point(resolved(entry.span), query.xy)? == Less)
                })?;
                if let Some(item) = group.get(left) {
                    query.boundary = ws.section_cmp_point(resolved(item.span), query.xy)? == Equal;
                }
                query.odd ^= left % 2 != 0;
            }
        }
        if width > heights.len() / 2 { break; }
        width *= 2;
    }
    Ok(())
}

fn fill_level(entries: &mut [Entry], spans: &[Span], width: usize, cancel: CancellationToken<'_>) -> Result<usize> {
    let mut used = 0;
    for (span, r) in spans.iter().enumerate() {
        observe(cancel)?;
        let first = r.lo.div_ceil(width);
        let stop = r.hi / width;
        if first >= stop { continue; }
        // 不能和另一完整兄弟归并的左右边缘节点才属于本层。
        if first % 2 != 0 {
            entries[used] = Entry { node: first, span };
            used += 1;
        }
        if stop % 2 != 0 {
            entries[used] = Entry { node: stop - 1, span };
            used += 1;
        }
    }
    Ok(used)
}
