//! 按源墙坐标从小到大核对每个有效带的覆盖。成品由冻结目录提供。

use super::{Route, directory, source_audit};
use crate::{PublishedRegion, error::{capacity_error, observe, rejected, require}, publication::payload::Payload};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_region_boundary::{orthogonal_strips::{Bounds, Extent, Range, Wall}, window_clip::ClipRational as Q};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

/// @brief 独立从两份实际输入证明覆盖，并与实际冻结结果建立矩形双射。
/// @pre route 只是待检查的选路提示，不承载可复用资格或材料证据。
/// @post 任何漏岛、多岛、错载体、非规范边或分量归属均拒绝。
/// @complexity N 为源边数，J 为有效带数，H 为边投影与带的命中数，R 为成品数。
/// 时间 O(N log(N+J+1)+H+R log(R+1))，台账内独占暂存 O(N+R)。
pub(super) fn verify(
    inputs: [&PublishedRegion; 2], route: Option<Route>, data: &Payload<'_>,
    ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<()> {
    let a = source_audit::enclosure(inputs[0], cancel)?;
    let b = source_audit::enclosure(inputs[1], cancel)?;
    let rectangles = directory::verify(data, ledger, cancel)?;
    let Some(window) = common(a, b) else {
        return require(route.is_none() && rectangles.as_slice().is_empty());
    };
    let Route { band_input, axis } = route.ok_or_else(rejected)?;
    require(band_input < 2 && axis < 2)?;
    let bands = audit_bands(inputs[band_input], axis, window, ledger, cancel)?;
    let mut rows = BudgetedScratch::try_allocate(ledger, bands.as_slice().len())?;
    for _ in bands.as_slice() {
        observe(cancel)?;
        rows.push(Material::default())?;
    }
    let normal = 1 - axis;
    let source = inputs[1 - band_input];
    let mut edges = BudgetedScratch::try_allocate(ledger, source.edge_count())?;
    for id in 0..source.edge_count() {
        observe(cancel)?;
        edges.push(source_audit::edge(source, id)?)?;
    }
    cosmos_intersection::try_sort(edges.as_mut_slice(), |a, b| {
        observe(cancel)?;
        Ok(a.bounds[normal][0].cmp(&b.bounds[normal][0]))
    })?;
    let bands = bands.as_slice();
    let mut accepted = 0usize;
    for &edge in edges.as_slice() {
        observe(cancel)?;
        let [lo, hi] = edge.bounds[axis];
        let after = bands.partition_point(|row| row[0] < hi);
        for (band, state) in bands[..after].iter().zip(rows.as_mut_slice()[..after].iter_mut()).rev() {
            observe(cancel)?;
            if band[1] <= lo { break; }
            let wall = spanning_wall(edge, normal, *band)?;
            if let Some(cut) = state.advance(wall, window[normal])? {
                let mut whole = window;
                whole[axis] = *band;
                whole[normal] = cut;
                require(rectangles.as_slice().binary_search(&whole).is_ok())?;
                accepted = accepted.checked_add(1).ok_or_else(capacity_error)?;
            }
        }
    }
    for row in rows.as_slice() {
        observe(cancel)?;
        require(row.inside.is_none())?;
    }
    // 各带互隔且每个状态只接受严格递增的墙，每个数学矩形恰访问一次。
    require(accepted == rectangles.as_slice().len())
}

fn common(a: Option<Bounds>, b: Option<Bounds>) -> Option<Bounds> {
    let [[x, y], [u, v]] = [a?, b?];
    let [left, right] = [x[0].max(u[0]), x[1].min(u[1])];
    let [bottom, top] = [y[0].max(v[0]), y[1].min(v[1])];
    (left < right && bottom < top).then_some([[left, right], [bottom, top]])
}

fn audit_bands<'a>(
    input: &PublishedRegion, axis: usize, window: Bounds, ledger: &'a ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedScratch<'a, Range>> {
    let slab = window[1 - axis];
    let mut walls = BudgetedScratch::try_allocate(ledger, input.edge_count())?;
    for id in 0..input.edge_count() {
        observe(cancel)?;
        let e = source_audit::edge(input, id)?;
        let [a, b] = e.bounds[1 - axis];
        if a < slab[1] && slab[0] < b { walls.push(spanning_wall(e, axis, slab)?)?; }
    }
    cosmos_intersection::try_sort(walls.as_mut_slice(), |a, b| {
        observe(cancel)?;
        Ok(a.0.cmp(&b.0))
    })?;
    let mut bands = BudgetedScratch::try_allocate(ledger, walls.as_slice().len() / 2)?;
    let mut material = Material::default();
    for &wall in walls.as_slice() {
        observe(cancel)?;
        if let Some(band) = material.advance(wall, window[axis])? { bands.push(band)?; }
    }
    require(material.inside.is_none())?;
    Ok(bands)
}

fn spanning_wall(edge: Extent, axis: usize, slab: Range) -> Result<Wall> {
    let (normal, enter) = edge.wall.ok_or_else(rejected)?;
    require(normal == axis && edge.bounds[1 - axis][0] <= slab[0]
        && slab[1] <= edge.bounds[1 - axis][1] && edge.bounds[axis][0] == edge.bounds[axis][1])?;
    Ok((edge.bounds[axis][0], enter))
}

#[derive(Default)]
struct Material {
    past: Option<Q>,
    inside: Option<Q>,
}

impl Material {
    /// 完整截面从负无穷外部开始，每次墙只允许一次有向翻转。
    fn advance(&mut self, (at, enter): Wall, clip: Range) -> Result<Option<Range>> {
        require(self.past.is_none_or(|previous| previous < at))?;
        self.past = Some(at);
        match (enter, self.inside.take()) {
            (true, None) => { self.inside = Some(at); Ok(None) }
            (false, Some(start)) => {
                let [a, b] = [start.max(clip[0]), at.min(clip[1])];
                Ok((a < b).then_some([a, b]))
            }
            _ => Err(rejected()),
        }
    }
}
