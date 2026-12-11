use crate::{CancellationToken, OffsetDistanceOperands, OffsetNearestPoints, Result};
use core::{cmp::Ordering, mem::size_of};

/// 源几何与外扩闭边界已随上层驻留计量，由专用内核按阶段重计实际借用。
pub fn offset_distance(
    operands: OffsetDistanceOperands<'_>, resident: u64, cancel: CancellationToken<'_>,
) -> Result<Option<OffsetNearestPoints>> {
    let control = size_of::<([OffsetDistanceOperands<'_>; 3], [CancellationToken<'_>; 2],
        [Result<Option<OffsetNearestPoints>>; 2])>();
    cosmos_region_boundary_checker::nearest_offset_with_resident_control(
        crate::offset_distance::sources(operands), cancel, super::with_control(resident, control)?,
    )
}

/// 精确比较原源平方距的非负根减偏置半径，与整纳米阈值的次序。
pub fn compare_offset_distance(
    value: &OffsetNearestPoints, threshold: u64, outer: u64, cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    value.distance_nm().compare_integer_nm_with_outer_control(threshold, cancel, outer)
}
