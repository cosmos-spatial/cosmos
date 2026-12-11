use super::{RegionPointLocation, edges::Edges, levels};
use crate::error::{capacity_error, observe};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{HorizontalPoint, HorizontalWorkspace, MonotoneBranch, PrimitiveFragment,
    split_horizontal, try_sort};
use cosmos_numeric::{QuadraticBranch, RadicalRef, RationalRef};
use cosmos_pointset_checker::Point;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::cmp::Ordering::{Equal, Greater, Less};

pub(super) type Coefficients<'a> = [RationalRef<'a, 'a>; 3];

pub(super) struct Query {
    pub(super) xy: [i32; 2],
    original: usize,
    pub(super) odd: bool,
    pub(super) boundary: bool,
    boundary_until: usize,
}

pub(super) struct Span {
    pub(super) lo: usize,
    pub(super) hi: usize,
    pub(super) source: usize,
    pub(super) side: Option<QuadraticBranch>,
}

pub(super) struct Height {
    pub(super) y: i32,
    pub(super) first: usize,
}

/// @brief 对全批查询按实际整纳米高度建立调用内索引。
/// @pre 冻结原边非穿越。剩余边路径只借未处理的完整游走，此时输出已存互补游走的定位。
/// @post 按排序前的唯一序号写回全部三态。水平闭段、上端点、极点命中先于穿越奇偶。
/// @complexity E 条边、M 个查询。索引存储 O(E+M)，外加独占精确暂存 O(G) 位。
pub(super) fn index(edges: Edges<'_>, input: &[Point], result: &mut [u8], ledger: &ResourceLedger,
    ws: &mut HorizontalWorkspace<'_, '_>, cancel: CancellationToken<'_>) -> Result<()>
{
    let mut order = BudgetedScratch::try_allocate(ledger, input.len())?;
    for (original, point) in input.iter().enumerate() {
        observe(cancel)?;
        order.push(Query { xy: [point.x(), point.y()], original, odd: false, boundary: false, boundary_until: 0 })?;
    }
    let queries = order.as_mut_slice();
    try_sort(queries, |a, b| {
        observe(cancel)?;
        Ok((a.xy[1], a.xy[0]).cmp(&(b.xy[1], b.xy[0])))
    })?;
    let mut heights = BudgetedScratch::<Height>::try_allocate(ledger, queries.len())?;
    for (first, query) in queries.iter().enumerate() {
        observe(cancel)?;
        let y = query.xy[1];
        if heights.as_slice().last().is_none_or(|last| last.y != y) {
            heights.push(Height { y, first })?;
        }
    }
    let heights = heights.as_slice();

    let capacity = edges.len().checked_mul(3).ok_or_else(capacity_error)?;
    let mut spans = BudgetedScratch::try_allocate(ledger, capacity)?;
    let mut sources = BudgetedScratch::try_allocate(ledger, edges.len())?;
    for edge in 0..edges.len() {
        observe(cancel)?;
        let source = ws.reborrow(&edges.read(edge, cancel)?)?;
        let view = ws.view(&source)?;
        let fragment = view.fragment();
        let source_index = sources.as_slice().len();
        let before = spans.as_slice().len();
        add_branches(fragment, queries, heights, &mut spans, source_index, ws)?;
        if before != spans.as_slice().len() {
            // 已将端点约束消费为有效高度秩。后续二分只需同一原片的载体系数。
            sources.push(source.into_coefficients())?;
        }
    }

    let mut until = 0;
    for (position, query) in queries.iter_mut().enumerate() {
        observe(cancel)?;
        until = until.max(query.boundary_until);
        query.boundary = position < until;
    }
    levels::apply(queries, heights, spans.as_slice(), sources.as_slice(), ledger, ws, cancel)?;
    for query in queries {
        observe(cancel)?;
        let position = if query.boundary { RegionPointLocation::Boundary }
            else if query.odd { RegionPointLocation::Interior } else { RegionPointLocation::Exterior };
        let out = &mut result[query.original];
        *out = match edges {
            Edges::All(_) => position,
            Edges::Remaining(..) => position.combine_disjoint_walks(RegionPointLocation::decode(*out)),
        } as u8;
    }
    Ok(())
}

fn add_branches(fragment: PrimitiveFragment<'_, '_, '_>, queries: &mut [Query], heights: &[Height],
    spans: &mut BudgetedScratch<'_, Span>, source: usize, ws: &mut HorizontalWorkspace<'_, '_>) -> Result<()>
{
    use HorizontalPoint::{End, Start};
    for branch in split_horizontal(fragment, &mut ws.predicates)?.into_iter().flatten() {
        match branch {
            MonotoneBranch::Horizontal => {
                let a = Start.coordinate(fragment, 0)?;
                let b = End.coordinate(fragment, 0)?;
                let bounds = if ws.predicates.bound_scalars(a, b)? == Greater { [b, a] } else { [a, b] };
                mark_boundary(queries, Start.coordinate(fragment, 1)?, bounds, ws)?;
            }
            MonotoneBranch::Crossing { low, high, circle_side } => {
                let hi_y = high.coordinate(fragment, 1)?;
                let lo = by_height(heights, low.coordinate(fragment, 1)?, ws)?;
                let hi = by_height(heights, hi_y, ws)?;
                if lo < hi { spans.push(Span { lo, hi, source, side: circle_side })?; }
                // 只在 [lo,hi) 计数。闭上端点仍需覆盖该高度的所有重号查询。
                let x = high.coordinate(fragment, 0)?;
                mark_boundary(queries, hi_y, [x, x], ws)?;
            }
        }
    }
    Ok(())
}

fn by_height(heights: &[Height], y: RadicalRef<'_, '_, '_>, ws: &mut HorizontalWorkspace<'_, '_>) -> Result<usize> {
    lower_bound(heights, |height| Ok(ws.coordinate_cmp(y, height.y)? == Greater))
}

fn mark_boundary(queries: &mut [Query], y: RadicalRef<'_, '_, '_>, [lo, hi]: [RadicalRef<'_, '_, '_>; 2],
    ws: &mut HorizontalWorkspace<'_, '_>) -> Result<()>
{
    let start = lower_bound(queries, |q| match ws.coordinate_cmp(y, q.xy[1])? {
        Equal => Ok(ws.coordinate_cmp(lo, q.xy[0])? == Greater),
        order => Ok(order == Greater),
    })?;
    let end = start + lower_bound(&queries[start..], |q| match ws.coordinate_cmp(y, q.xy[1])? {
        Equal => Ok(ws.coordinate_cmp(hi, q.xy[0])? != Less),
        order => Ok(order == Greater),
    })?;
    // 只写范围起点，后续前缀最大值一次并齐；多条边共点和任意重复查询不放大成本。
    if start < end { queries[start].boundary_until = queries[start].boundary_until.max(end); }
    Ok(())
}

pub(super) fn lower_bound<T>(values: &[T], mut left: impl FnMut(&T) -> Result<bool>) -> Result<usize> {
    let (mut lo, mut hi) = (0, values.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if left(&values[mid])? { lo = mid + 1; } else { hi = mid; }
    }
    Ok(lo)
}
