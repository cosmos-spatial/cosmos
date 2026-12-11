//! 实际有向边的精确安全区间。斜线取端点盒，圆弧取围住整圆的方盒。

use crate::{PublishedRegion, PublishedRegionGeometry, RegionPoint, RegionRational,
    error::{observe, rejected}, publication::window::source::parts};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_region_boundary::{orthogonal_strips::{Bounds, Extent}, window_clip::ClipRational as Q};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

pub(super) fn read<'a>(
    input: &PublishedRegion, ledger: &'a ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Option<BudgetedScratch<'a, Extent>>> {
    let mut extents = BudgetedScratch::try_allocate(ledger, input.edge_count())?;
    for id in 0..input.edge_count() {
        observe(cancel)?;
        let Some(edge) = extent(input, id)? else { return Ok(None); };
        extents.push(edge)?;
    }
    Ok(Some(extents))
}

/// @brief 对冻结原边建立安全投影，同时识别有向正交直墙。
/// @pre 原区域已签发，实际线段由端点确定，弧在声明的圆上，内部恒位于有向边左侧。
/// @return 精确有理投影超出定宽时返回 None。弧只读圆载体，允许任何弧向和代数端点。
/// @complexity 按受限幅值和固定坐标数计算，时间及控制空间 O(1)。
pub(super) fn extent(region: &PublishedRegion, id: usize) -> Result<Option<Extent>> {
    let edge = region.edge(id).ok_or_else(rejected)?;
    match edge.geometry {
        PublishedRegionGeometry::Segment { .. } => {
            let [a, b] = edge.endpoints;
            let [Some([x, y]), Some([u, v])] = [point(region.point(a).ok_or_else(rejected)?),
                point(region.point(b).ok_or_else(rejected)?)] else { return Ok(None); };
            let wall = if x == u && y != v { Some((0, y > v)) }
                else if y == v && x != u { Some((1, x < u)) } else { None };
            Ok(Some(Extent { bounds: [[x.min(u), x.max(u)], [y.min(v), y.max(v)]], wall }))
        }
        PublishedRegionGeometry::Arc { h, k, radius_squared, .. } =>
            Ok(circle_box(h, k, radius_squared).map(|bounds| Extent { bounds, wall: None })),
    }
}

fn circle_box(h: RegionRational<'_>, k: RegionRational<'_>, radius_squared: RegionRational<'_>) -> Option<Bounds> {
    let [n, d] = parts(radius_squared)?;
    if n <= 0 { return None; }
    let floor = (n as u64 / d as u64).isqrt();
    // ceil(sqrt(n/d)) 用整数平方复核。它只是包围盒外界，未改变解析弧。
    let exact = i128::from(floor) * i128::from(floor) * i128::from(d) == i128::from(n);
    let radius = Q::new(i128::from(floor) + i128::from(!exact), 1)?;
    let (h, k) = (rational(h)?, rational(k)?);
    Some([[h.sub(radius)?, h.add(radius)?], [k.sub(radius)?, k.add(radius)?]])
}

pub(super) fn point(RegionPoint([x, y]): RegionPoint<'_>) -> Option<[Q; 2]> {
    if x.radical().is_some() || y.radical().is_some() { return None; }
    Some([rational(x.center())?, rational(y.center())?])
}

pub(super) fn rational(value: RegionRational<'_>) -> Option<Q> {
    let [n, d] = parts(value)?;
    let q = Q::new(i128::from(n), i128::from(d))?;
    // 冻结候选的数值须为规范约分表示。排除不能产生规范负常数的坐标。
    (q.parts() == [n, d] && n != i64::MIN).then_some(q)
}
