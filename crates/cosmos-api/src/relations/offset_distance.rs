use crate::{CancellationToken, Result};
use cosmos_region_boundary_checker::{OffsetDistanceOperands as Source, nearest_offset_published_points};
use core::mem::size_of;
mod operands;

pub use cosmos_region_boundary_checker::{OffsetDistanceNm, OffsetNearestCoordinate, OffsetSquaredDistance,
    PublishedOffsetNearestPoints as OffsetNearestPoints};

pub use operands::OffsetDistanceOperands;

/// 返回闭圆盘外扩结果与另一侧闭几何的精确平方距离及有序点对。
/// 代数侧须由 `offset_region` 或 `offset_convex_polygon` 产生，可用
/// `AlgebraicRegion::disk_offset_measurement_radius_nm` 查询。先检查外扩资格，合同不符报 `ContractMismatch`。
/// 资格检查通过后，任一侧为空时直接返回 `Ok(None)`，否则进入普通源量测并检查普通点的共同二次域。
/// 结果自持，接触及重叠的两个见证是同一公共点。
pub fn nearest_offset_points(inputs: OffsetDistanceOperands<'_>) -> Result<Option<OffsetNearestPoints>> {
    nearest_offset_points_with_cancel(inputs, CancellationToken::empty())
}

/// 可取消的闭圆盘外扩最近点对量测。入口先观察取消，再检查外扩资格。取消或资源失败没有部分结果。
pub fn nearest_offset_points_with_cancel(
    inputs: OffsetDistanceOperands<'_>, cancel: CancellationToken<'_>,
) -> Result<Option<OffsetNearestPoints>> {
    let outer = size_of::<([OffsetDistanceOperands<'_>; 3], [CancellationToken<'_>; 2],
        [Result<Option<OffsetNearestPoints>>; 2])>() as u64;
    nearest_offset_published_points(sources(inputs), cancel, outer)
}

pub(crate) fn sources(inputs: OffsetDistanceOperands<'_>) -> Source<'_> {
    match inputs {
        OffsetDistanceOperands::OffsetLeft(a, b) => Source::OffsetLeft(&a.0, b.source()),
        OffsetDistanceOperands::OffsetRight(a, b) => Source::OffsetRight(a.source(), &b.0),
        OffsetDistanceOperands::Both(a, b) => Source::Both(&a.0, &b.0),
    }
}
