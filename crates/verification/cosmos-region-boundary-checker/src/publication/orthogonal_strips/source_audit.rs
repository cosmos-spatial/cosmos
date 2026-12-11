//! Checker 直接以解析载体及实际有向端点核对整个输入，再建立包围与横截的证据。

use super::source::{point, rational};
use crate::{PublishedRegion, PublishedRegionGeometry, RegionRational, error::{observe, rejected, require},
    publication::window::source::parts};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::IntegerSign::Zero;
use cosmos_region_boundary::{orthogonal_strips::{Bounds, Extent}, window_clip::ClipRational as Q};

pub(super) fn enclosure(input: &PublishedRegion, cancel: CancellationToken<'_>) -> Result<Option<Bounds>> {
    let mut enclosure: Option<Bounds> = None;
    for id in 0..input.edge_count() {
        observe(cancel)?;
        let candidate = edge(input, id)?.bounds;
        enclosure = Some(match enclosure {
            None => candidate,
            Some([[a, b], [c, d]]) => [[candidate[0][0].min(a), candidate[0][1].max(b)],
                [candidate[1][0].min(c), candidate[1][1].max(d)]],
        });
    }
    Ok(enclosure)
}

/// @brief 从真实冻结载体验证墙的轴及方向；解析圆盒以单调的整数平方不等式建立。
/// @pre 读取同次调用两份原始已签发载荷，不读取 Producer 的边范围缓存。
/// @complexity 有理数幅值有固定宽度，圆半径至多二分 32 步，时间与控制空间 O(1)。
pub(super) fn edge(input: &PublishedRegion, id: usize) -> Result<Extent> {
    let edge = input.edge(id).ok_or_else(rejected)?;
    match edge.geometry {
        PublishedRegionGeometry::Arc { h, k, radius_squared, .. } => {
            Ok(Extent { bounds: circle(h, k, radius_squared)?, wall: None })
        }
        PublishedRegionGeometry::Segment { a, b, .. } => {
            let get_point = |i| point(input.point(i).ok_or_else(rejected)?).ok_or_else(rejected);
            let [p, q] = [get_point(edge.endpoints[0])?, get_point(edge.endpoints[1])?];
            let wall = match (matches!(a.sign(), Zero), matches!(b.sign(), Zero)) {
                (false, true) => Some(wall(0, p, q)?),
                (true, false) => Some(wall(1, p, q)?),
                (false, false) => { require(p[0] != q[0] && p[1] != q[1])?; None }
                _ => return Err(rejected()),
            };
            Ok(Extent { bounds: [[p[0].min(q[0]), p[0].max(q[0])],
                [p[1].min(q[1]), p[1].max(q[1])]], wall })
        }
    }
}

fn wall(axis: usize, p: [Q; 2], q: [Q; 2]) -> Result<(usize, bool)> {
    let side = 1 - axis;
    // 原发布记录已经证明端点在载体上，此处核对实际法向和有向端点。
    require(p[axis] == q[axis] && p[side] != q[side])?;
    // 竖边向下使东侧为左，横边向右使北侧为左。
    Ok((axis, (p[side] < q[side]) == (axis == 1)))
}

fn circle(h: RegionRational<'_>, k: RegionRational<'_>, squared: RegionRational<'_>) -> Result<Bounds> {
    let [n, d] = parts(squared).ok_or_else(rejected)?;
    require(n > 0)?;
    let encloses = |distance: u64| {
        let d2 = u128::from(distance) * u128::from(distance);
        d2 * (d as u128) >= n as u128
    };
    let (mut lower, mut upper) = (0, u64::from(u32::MAX));
    // r 的定宽范围保证 upper²*d < 2^127；本比较含弧段未显式记录的所有轴极值。
    while upper - lower > 1 {
        let m = lower + (upper - lower) / 2;
        if encloses(m) { upper = m; } else { lower = m; }
    }
    require(encloses(upper) && !encloses(lower))?;
    let distance = Q::new(i128::from(upper), 1).ok_or_else(rejected)?;
    let range = |center| {
        let value = rational(center).ok_or_else(rejected)?;
        Ok([value.sub(distance).ok_or_else(rejected)?, value.add(distance).ok_or_else(rejected)?])
    };
    Ok([range(h)?, range(k)?])
}
