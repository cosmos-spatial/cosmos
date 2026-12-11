//! 有向墙按穿过的材料带归组，再构造各带内的独立矩形。

use super::{Bounds, Extent, Range, Route, Wall, clip_ordered_walls, clip_walls, common, include, rectangle_edges};
use crate::{cross_profile::BoundaryEdge, storage::{capacity_error, observe}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

pub struct Candidate<'a> {
    pub route: Option<Route>,
    pub edges: BudgetedScratch<'a, BoundaryEdge>,
    pub walks: usize,
}

/// @brief 从落入第一侧材料带的另一侧有向墙构造相互分离的正面积矩形。
/// @pre 使用同次账目。每表覆盖独立的真实已发布有向边界，原边材料在左，区间安全含边。
/// @return 数值超域或找不到有效方向返回 None。边与有效开带相交且不能证明贯穿时保守退出。
/// @complexity 输入 N 条边、J 条带、H 个实际边投影-带命中，时间
/// O(N log(N+1)+N log(J+1)+H log(H+1))，暂存 O(N+H)，独占账目。
pub fn candidate<'a>(
    sources: [&[Extent]; 2], ledger: &'a ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Option<Candidate<'a>>> {
    let mut bounds = [None; 2];
    for (source, bound) in sources.iter().zip(bounds.iter_mut()) {
        for edge in *source {
            observe(cancel)?;
            include(bound, edge.bounds);
        }
    }
    let Some(window) = common(bounds) else {
        return Ok(Some(Candidate { route: None, edges: BudgetedScratch::try_allocate(ledger, 0)?, walks: 0 }));
    };
    for band_input in 0..2 {
        let [bands, other] = [sources[band_input], sources[1 - band_input]];
        for axis in 0..2 {
            observe(cancel)?;
            let Some(ranges) = band_material(bands, axis, window, ledger, cancel)? else { continue; };
            let Some((edges, walks)) = band_intersections(other, axis, ranges.as_slice(), window, ledger, cancel)? else {
                continue;
            };
            return Ok(Some(Candidate { route: Some(Route { band_input, axis }), edges, walks }));
        }
    }
    Ok(None)
}

fn band_material<'a>(
    edges: &[Extent], axis: usize, window: Bounds, ledger: &'a ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Option<BudgetedScratch<'a, Range>>> {
    let mut walls = BudgetedScratch::try_allocate(ledger, edges.len())?;
    for edge in edges {
        observe(cancel)?;
        let range = edge.bounds[1 - axis];
        let slab = window[1 - axis];
        if range[1] <= slab[0] || range[0] >= slab[1] { continue; }
        let Some(wall) = crossed(*edge, axis, slab) else { return Ok(None); };
        walls.push(wall)?;
    }
    let mut ranges = BudgetedScratch::try_allocate(ledger, walls.as_slice().len() / 2)?;
    if !clip_walls(walls.as_mut_slice(), window[axis], cancel, |range| ranges.push(range))? { return Ok(None); }
    Ok(Some(ranges))
}

fn crossed(edge: Extent, axis: usize, [lo, hi]: Range) -> Option<Wall> {
    let [a, b] = edge.bounds[1 - axis];
    let (normal, enter) = edge.wall?;
    (normal == axis && a <= lo && hi <= b).then_some((edge.bounds[axis][0], enter))
}

fn band_intersections<'a>(
    edges: &[Extent], axis: usize, bands: &[Range], window: Bounds,
    ledger: &'a ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Option<(BudgetedScratch<'a, BoundaryEdge>, usize)>> {
    let mut count = 0usize;
    let normal = 1 - axis;
    if !visit_hits(edges, axis, bands, cancel, |_, _| {
        count = count.checked_add(1).ok_or_else(capacity_error)?;
        Ok(())
    })? { return Ok(None); }
    let mut hits = BudgetedScratch::try_allocate(ledger, count)?;
    if !visit_hits(edges, axis, bands, cancel, |index, wall| hits.push((index, wall)))? { return Ok(None); }
    cosmos_intersection::try_sort(hits.as_mut_slice(), |a, b| {
        observe(cancel)?;
        Ok((a.0, a.1.0).cmp(&(b.0, b.1.0)))
    })?;
    let limit = (count / 2).checked_mul(4).ok_or_else(capacity_error)?;
    let mut edges = BudgetedScratch::try_allocate(ledger, limit)?;
    let mut walks = 0usize;
    let mut remaining = hits.as_slice();
    while let Some(&(band, _)) = remaining.first() {
        observe(cancel)?;
        // 带号已排序，二分带尾最多检查机器字位数个槽，随后仍逐对墙观察取消。
        let end = remaining.partition_point(|hit| hit.0 == band);
        let (group, rest) = remaining.split_at(end);
        remaining = rest;
        let mut bounds = window;
        bounds[axis] = bands[band];
        let mut representable = true;
        let valid = clip_ordered_walls(group.iter().map(|h| h.1), window[normal], cancel, |range| {
            bounds[normal] = range;
            let id = walks.checked_add(1).ok_or_else(capacity_error)?;
            let Some(rectangle) = rectangle_edges(bounds, id) else { representable = false; return Ok(()); };
            for edge in rectangle { edges.push(edge)?; }
            walks = id;
            Ok(())
        })?;
        if !valid || !representable { return Ok(None); }
    }
    Ok(Some((edges, walks)))
}

/// 投影只访问第一处可能相交的开带之后的连续命中。端点恰好落在带边缘不跨带。
fn visit_hits(
    edges: &[Extent], axis: usize, bands: &[Range], cancel: CancellationToken<'_>,
    mut visit: impl FnMut(usize, Wall) -> Result<()>,
) -> Result<bool> {
    for &edge in edges {
        observe(cancel)?;
        let [lo, hi] = edge.bounds[axis];
        let first = bands.partition_point(|band| band[1] <= lo);
        for (offset, &band) in bands[first..].iter().enumerate() {
            observe(cancel)?;
            if hi <= band[0] { break; }
            let Some(wall) = crossed(edge, 1 - axis, band) else { return Ok(false); };
            visit(first + offset, wall)?;
        }
    }
    Ok(true)
}
