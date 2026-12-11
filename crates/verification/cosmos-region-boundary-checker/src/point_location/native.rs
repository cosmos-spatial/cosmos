use super::RegionPointLocation;
use crate::{PublishedRegion, PublishedRegionEdge, PublishedRegionGeometry, RegionRational, error::observe};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_intersection::ArcDirection;
use cosmos_numeric::IntegerSign;

pub(super) const QUERY_LIMIT: i64 = 1_000_000_000;

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) struct Circle {
    pub(super) center: [i32; 2],
    pub(super) diameter: u32,
}

impl Circle {
    /// @brief 从已发布完整游走识别整纳米圆心及整数直径的整圆。
    /// @pre `walk_id` 属于同一不可变 Region。其边端、载体、闭合和区域材料语义已获签发。
    /// @post 返回值绑定此游走的两条实际同向、端点互换、载体相同的开弧，其闭支撑恰为整圆。
    /// @complexity 常数次定长整数与目录读取。其他合法形状交由通用精确定位。
    pub(super) fn from_walk(region: &PublishedRegion, walk_id: usize) -> Result<Option<Self>> {
        let Some([a, b]) = complementary_edges(region, walk_id)? else { return Ok(None); };
        let Some((first, clockwise)) = terms(a) else { return Ok(None); };
        Ok((terms(b) == Some((first, clockwise))).then_some(first))
    }

    /// 双倍整数闭盒完整包含圆及盘。计算不受 P0 查询坐标范围的裁剪。
    pub(super) fn bounds(self) -> [[i64; 2]; 2] {
        let d = i64::from(self.diameter);
        let middle = self.center.map(|p| 2 * i64::from(p));
        [middle.map(|p| p - d), middle.map(|p| p + d)]
    }

    /// 精确比较双倍径向平方。P0 坐标的双倍差绝对值不超过 4×10⁹，平方和在 i128 内。
    pub(super) fn location(self, point: [i32; 2]) -> RegionPointLocation {
        let [x, y] = core::array::from_fn(|axis| i128::from(point[axis]) - i128::from(self.center[axis]));
        match (4 * (x * x + y * y)).cmp(&i128::from(self.diameter).pow(2)) {
            core::cmp::Ordering::Less => RegionPointLocation::Interior,
            core::cmp::Ordering::Equal => RegionPointLocation::Boundary,
            core::cmp::Ordering::Greater => RegionPointLocation::Exterior,
        }
    }
}

/// 从同一已签发游走读取恰有互反不同端点的两条原边。载体和方向由调用者核对。
pub(super) fn complementary_edges(region: &PublishedRegion, id: usize) -> Result<Option<[PublishedRegionEdge<'_>; 2]>> {
    let walk = region.walk(id).ok_or_else(invariant)?;
    if walk.edge_count() != 2 { return Ok(None); }
    let mut ids = walk.edges();
    let a = region.edge(ids.next().ok_or_else(invariant)?).ok_or_else(invariant)?;
    let b = region.edge(ids.next().ok_or_else(invariant)?).ok_or_else(invariant)?;
    Ok((a.endpoints == [b.endpoints[1], b.endpoints[0]] && a.endpoints[0] != a.endpoints[1]).then_some([a, b]))
}

pub(super) fn can_try(region: &PublishedRegion) -> bool {
    region.walk_count().checked_mul(2) == Some(region.edge_count())
}

pub(super) fn locate(region: &PublishedRegion, xy: [i32; 2], cancel: CancellationToken<'_>) -> Result<Option<RegionPointLocation>> {
    let mut odd = false;
    for i in 0..region.walk_count() {
        observe(cancel)?;
        let Some(disk) = Circle::from_walk(region, i)? else { return Ok(None); };
        match disk.location(xy) {
            RegionPointLocation::Boundary => return Ok(Some(RegionPointLocation::Boundary)),
            RegionPointLocation::Interior => odd = !odd,
            RegionPointLocation::Exterior => (),
        }
    }
    Ok(Some(if odd { RegionPointLocation::Interior } else { RegionPointLocation::Exterior }))
}

fn terms(edge: PublishedRegionEdge<'_>) -> Option<(Circle, bool)> {
    let PublishedRegionGeometry::Arc { h, k, radius_squared, direction } = edge.geometry else { return None; };
    let center = [coordinate(h)?, coordinate(k)?];
    if !matches!(radius_squared.sign(), IntegerSign::Positive) { return None; }
    let &[d @ (1 | 2 | 4)] = radius_squared.denominator_limbs() else { return None; };
    let scaled = 4 * u128::from(magnitude(radius_squared.numerator_limbs())?) / u128::from(d);
    let diameter = scaled.isqrt();
    if diameter == 0 || diameter * diameter != scaled { return None; }
    let disk = Circle { center, diameter: u32::try_from(diameter).ok()? };
    Some((disk, matches!(direction, ArcDirection::Clockwise)))
}

fn coordinate(value: RegionRational<'_>) -> Option<i32> {
    if value.denominator_limbs() != [1] { return None; }
    let magnitude = i32::try_from(magnitude(value.numerator_limbs())?).ok()?;
    if i64::from(magnitude) > QUERY_LIMIT { return None; }
    Some(if matches!(value.sign(), IntegerSign::Negative) { -magnitude } else { magnitude })
}

pub(super) fn magnitude(words: &[u32]) -> Option<u64> {
    match words {
        [] => Some(0),
        &[lo] => Some(u64::from(lo)),
        &[lo, hi] => Some(u64::from(hi) << 32 | u64::from(lo)),
        _ => None,
    }
}

fn invariant() -> Error { Error::new(ErrorCode::InternalInvariantViolation) }

pub(super) fn control_bytes() -> u64 {
    use crate::PublishedRegionWalk;
    core::mem::size_of::<([PublishedRegionWalk<'_>; 3], [PublishedRegionEdge<'_>; 6],
        [Option<(Circle, bool)>; 6], [RegionRational<'_>; 12], [i128; 16], [usize; 18])>() as u64
}
