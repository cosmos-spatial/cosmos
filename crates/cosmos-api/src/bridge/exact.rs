use super::{with_control};
use crate::{CancellationToken, Region, Result, WireSet};
use cosmos_intersection::ContourInput;
use cosmos_region_boundary_checker::publish_raw_directed_region_with_outer_control;
use cosmos_support_checker::publish_raw_support_with_outer_control;
use core::mem::size_of;

/// 已检借用进入严格精确造面。调用方只补发布批尚未覆盖的上层存储。
pub fn region_exact(contours: &[ContourInput<'_, '_, '_>], outer: u64, cancel: CancellationToken<'_>) -> Result<Region> {
    let control = size_of::<([&[ContourInput<'_, '_, '_>]; 2], [Result<Region>; 2], u64)>();
    publish_raw_directed_region_with_outer_control(contours, cancel, with_control(outer, control)?)
        .map(Region)
}

/// 已检借用进入精确支撑发布，保留开放与闭合遍历的来源关系。
pub fn wire_exact(contours: &[ContourInput<'_, '_, '_>], outer: u64, cancel: CancellationToken<'_>) -> Result<WireSet> {
    let outer = super::with_state_covered(outer, cancel)?;
    let control = size_of::<([&[ContourInput<'_, '_, '_>]; 2], [Result<WireSet>; 2], u64)>();
    publish_raw_support_with_outer_control(contours, cancel, with_control(outer, control)?)
        .map(WireSet)
}
