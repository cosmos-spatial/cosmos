mod distance_geometry;

use crate::{CancellationToken, Result};
use cosmos_region_boundary_checker::nearest_published_points;
use core::mem::size_of;

pub use cosmos_region_boundary_checker::{DistanceNm, PublishedNearestPoints as NearestPoints};
pub use distance_geometry::DistanceGeometry;

/// 返回精确平方距离（nm²）及一组达到它的有序点对。
/// 左、右点分别属于对应输入，接触或重叠时为同一真实公共点。
/// 两侧之一为空时直接返回 `Ok(None)`。两侧均非空时检查普通精确点的共同二次域。
/// 并列时任选一组。结果可独立保存。
pub fn nearest_points(left: DistanceGeometry<'_>, right: DistanceGeometry<'_>) -> Result<Option<NearestPoints>> {
    nearest_points_with_cancel(left, right, CancellationToken::empty())
}

/// 可取消的最近点对量测。入口先观察取消，再处理空集。失败或取消时没有部分结果。
pub fn nearest_points_with_cancel(
    left: DistanceGeometry<'_>, right: DistanceGeometry<'_>, cancel: CancellationToken<'_>,
) -> Result<Option<NearestPoints>> {
    nearest_with_outer_control(left, right, cancel, 0)
}

pub(crate) fn nearest_with_outer_control(
    left: DistanceGeometry<'_>, right: DistanceGeometry<'_>, cancel: CancellationToken<'_>, outer: u64,
) -> Result<Option<NearestPoints>> {
    let control = size_of::<([DistanceGeometry<'_>; 4], [CancellationToken<'_>; 2],
        [Result<Option<NearestPoints>>; 2])>();
    nearest_published_points(left.source(), right.source(), cancel, crate::bridge::with_control(outer, control)?)
}
