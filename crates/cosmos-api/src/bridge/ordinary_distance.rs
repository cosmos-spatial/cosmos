use crate::{CancellationToken, DistanceGeometry, NearestPoints, Result};

/// 普通几何量测保留源二次域和原生可再入坐标。
pub fn ordinary_distance(
    a: DistanceGeometry<'_>, b: DistanceGeometry<'_>, outer: u64, cancel: CancellationToken<'_>,
) -> Result<Option<NearestPoints>> {
    crate::nearest_points::nearest_with_outer_control(a, b, cancel, super::with_state_covered(outer, cancel)?)
}

pub fn ordinary_distance_covered(a: DistanceGeometry<'_>, b: DistanceGeometry<'_>) -> Result<u64> {
    cosmos_region_boundary_checker::ordinary_distance_borrowed_bytes([a.source(), b.source()])
}
