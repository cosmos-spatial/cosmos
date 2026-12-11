use crate::{CancellationToken, Region, RegionIntersectionDimension, Result};
use cosmos_region_boundary_checker::intersection_dimension_published_regions_with_outer_control;
use core::mem::size_of;

/// 查询两个闭区域普通交的最高维。空集、点、曲段和面积分别返回独立枚举值。
///
/// 两个完整规范圆盘直接比较精确圆心距；一般区域从同一份经过核验的排列判读。
/// 查询只返回维度值，省去构造分维载荷。
pub fn intersection_dimension(a: &Region, b: &Region) -> Result<RegionIntersectionDimension> {
    intersection_dimension_with_cancel(a, b, CancellationToken::empty())
}

/// 可取消的最高维查询。取消、容量、核验或预算错误从本次查询返回。
pub fn intersection_dimension_with_cancel(
    a: &Region, b: &Region, cancel: CancellationToken<'_>,
) -> Result<RegionIntersectionDimension> {
    let control = size_of::<(
        [[&Region; 2]; 3], [CancellationToken<'_>; 3], [Result<RegionIntersectionDimension>; 3],
        [Result<bool>; 2], u64,
    )>() as u64;
    intersection_dimension_published_regions_with_outer_control(&a.0, &b.0, cancel, control)
}

/// 两份闭区域至少共享一个点时为真。沿最高维查询路径计算。
pub fn intersects(a: &Region, b: &Region) -> Result<bool> {
    intersects_with_cancel(a, b, CancellationToken::empty())
}

/// 可取消的闭区域相交查询。
pub fn intersects_with_cancel(a: &Region, b: &Region, cancel: CancellationToken<'_>) -> Result<bool> {
    Ok(intersection_dimension_with_cancel(a, b, cancel)? != RegionIntersectionDimension::Empty)
}

/// 普通交非空且最高维为点或曲段时为真。沿最高维查询路径计算。
pub fn touches(a: &Region, b: &Region) -> Result<bool> {
    touches_with_cancel(a, b, CancellationToken::empty())
}

/// 可取消的仅接触查询。
pub fn touches_with_cancel(a: &Region, b: &Region, cancel: CancellationToken<'_>) -> Result<bool> {
    Ok(matches!(
        intersection_dimension_with_cancel(a, b, cancel)?,
        RegionIntersectionDimension::Point | RegionIntersectionDimension::Curve
    ))
}
