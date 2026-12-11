use crate::{CancellationToken, Error, ErrorCode, Point, RawPoint32, Result};
use cosmos_pointset::{Orientation, compare_point_segment_squared_distance, orientation};
use cosmos_region_boundary_checker::PublishedAlgebraicRegion;
use core::cmp::Ordering;

pub use cosmos_region_boundary_checker::RegionPointLocation as AlgebraicPointLocation;

/// @brief 通过精确半平面和原凸多边形的闭集距离判定圆盘外扩的位置。
/// @pre 查询点为合法 P0。原边顺材料在左，来自冻结的已检特征点。
/// @complexity M 条原边用 O(M) 时间，辅助空间 O(1)，无分配。
pub(super) fn locate(
    region: &PublishedAlgebraicRegion, p: Point, cancel: CancellationToken<'_>, outer: u64,
) -> Result<AlgebraicPointLocation> {
    use AlgebraicPointLocation::{Boundary, Exterior, Interior};
    observe(cancel)?;
    if let Some(value) = region.locate_published_with_outer_control(p, cancel, outer)? {
        return Ok(match value {
            Ordering::Less => Exterior,
            Ordering::Equal => Boundary,
            Ordering::Greater => Interior,
        });
    }
    let count = region.disk_offset_vertex_count();
    let radius = u64::from(region.disk_offset_radius());
    // u32 半径平方在 u64；距离谓词内部用 u128 精确比较交叉相乘。
    let threshold = radius * radius;
    let read = |i| -> Result<Point> {
        let [x, y] = region.disk_offset_vertex(i)
            .ok_or_else(|| Error::new(ErrorCode::InternalInvariantViolation))?;
        Point::try_from_i32(RawPoint32::new(x, y))
    };
    let start = read(0)?;
    let mut a = start;
    let mut inside = true;
    let mut boundary = false;
    for i in 0..count {
        observe(cancel)?;
        let b = if i + 1 == count { start } else { read(i + 1)? };
        match orientation(a, b, p) {
            Orientation::Counterclockwise => {},
            Orientation::Clockwise if radius == 0 => return Ok(Exterior),
            Orientation::Clockwise => inside = false,
            Orientation::Collinear if radius == 0 => boundary = true,
            Orientation::Collinear => {},
        }
        if radius > 0 {
            match compare_point_segment_squared_distance(p, [a, b], threshold) {
                Ordering::Less => return Ok(Interior),
                Ordering::Equal => boundary = true,
                Ordering::Greater => {},
            }
        }
        a = b;
    }
    observe(cancel)?;
    if radius > 0 && inside { return Ok(Interior); }
    if boundary { return Ok(Boundary); }
    Ok(if inside { Interior } else { Exterior })
}

fn observe(cancel: CancellationToken<'_>) -> Result<()> {
    if cancel.is_cancelled() { Err(Error::new(ErrorCode::Cancelled)) } else { Ok(()) }
}
