use crate::{CancellationToken,PointSet,Region,Result};
use cosmos_region_boundary_checker::buffer_published_points;
use core::mem::size_of;

/// 取所有 P0 点与半径为整纳米的闭圆盘之和，返回精确二维正则材料。
/// 空点集或零半径返回空区域。边界使用真实计算坐标，可超出 P0。
pub fn buffer_points(source:&PointSet,radius_nm:u32)->Result<Region> {
    buffer_points_with_cancel(source,radius_nm,CancellationToken::empty())
}

/// 可取消的点集闭圆盘缓冲。所有准备、检查和最终返回均使用单账。
pub fn buffer_points_with_cancel(source:&PointSet,radius_nm:u32,cancel:CancellationToken<'_>)->Result<Region> {
    apply(source,2*u64::from(radius_nm),cancel)
}

/// 按整纳米直径缓冲。奇数直径精确保留半纳米半径。
pub fn buffer_points_by_diameter(source:&PointSet,diameter_nm:u32)->Result<Region> {
    buffer_points_by_diameter_with_cancel(source,diameter_nm,CancellationToken::empty())
}

/// 可取消的指定直径点集缓冲。
pub fn buffer_points_by_diameter_with_cancel(
    source:&PointSet,diameter_nm:u32,cancel:CancellationToken<'_>,
) -> Result<Region> {
    apply(source,u64::from(diameter_nm),cancel)
}

fn apply(source:&PointSet,twice_radius:u64,cancel:CancellationToken<'_>)->Result<Region> {
    let control=size_of::<([Result<Region>;4],[CancellationToken<'_>;4],[u64;4],[&PointSet;4])>() as u64;
    buffer_published_points(source,twice_radius,cancel,control).map(Region)
}
