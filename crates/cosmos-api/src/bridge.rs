//! Bridge 专用计量入口，衔接已活存储与既有精确内核。
mod advanced;
mod component_locations;
mod exact;
mod material;
mod offset;
mod ordinary_distance;
mod parts;
mod preview;
pub mod algebraic_projection;
pub mod projection_width;
pub mod scene;
mod query;
mod round_boundary;
mod views;
mod wire_contacts;
mod wire_visits;

use crate::{
    AlgebraicDistanceGeometry, AlgebraicNearestPoints, CancellationToken, DirectedFragment,
    Grid, GridExport, GridGeometry, Region, Result, WireSet,
};
use core::{cmp::Ordering, mem::size_of};

pub use cosmos_region_boundary_checker::MaterialBooleanOperation;
pub use advanced::*;
pub use component_locations::*;
pub use exact::{region_exact, wire_exact};
pub use material::*;
pub use offset::*;
pub use ordinary_distance::*;
pub use parts::*;
pub use preview::*;
pub use query::*;
pub use round_boundary::*;
pub use views::*;
pub use wire_contacts::*;
pub use wire_visits::*;
pub use cosmos_intersection::{
    ContourClosure, ContourInput, FragmentInputLimbs, PrimitiveFragment, QuadraticInputLimbs,
    RationalInputLimbs, ReborrowedFragment, ReborrowedFragmentView, check_rational_input,
};
pub use cosmos_numeric::{
    NaturalCapacity, QuadraticRef, RationalRef, RationalWorkspace, add_rational, div_rational,
    mul_rational, rational_arithmetic_capacity, sub_rational,
};

const TOKEN: CancellationToken<'static> = CancellationToken::empty();

/// 构造整纳米矩形，附加仍活的上层存储。
pub fn rectangle(lower: [i32; 2], upper: [i32; 2], outer: u64, cancel: CancellationToken<'_>) -> Result<Region> {
    crate::rectangle::publish_with_outer_control(lower, upper, outer, cancel)
}

/// 造面仍走材料在左的严格线弧边界路径，转接轮廓按实际借用范围计量。
pub fn region(contours: &[&[DirectedFragment]], outer: u64, cancel: CancellationToken<'_>) -> Result<Region> {
    fill(contours, None, outer, cancel)
}

/// 整纳米线弧选面，严格规则及显式填充共用同一输入与账目。
pub fn fill(
    contours: &[&[DirectedFragment]], rule: Option<crate::FillRule>, outer: u64, cancel: CancellationToken<'_>,
) -> Result<Region> {
    use cosmos_region_boundary_checker::publish_integer_contours;
    let control = size_of::<([&[&[DirectedFragment]]; 3], [Result<Region>; 3], Option<crate::FillRule>, [u64; 2])>();
    publish_integer_contours(contours, rule, cancel, with_control(outer, control)?).map(Region)
}

/// 沿用有序布尔的精确输入和发布语义，并合入上层存储。
pub fn boolean(
    a: &Region,
    b: &Region,
    operation: MaterialBooleanOperation,
    outer: u64, cancel: CancellationToken<'_>,
) -> Result<Region> {
    // 线弧并集的固定控制另外登记了实际借用的取消状态。
    let outer = if operation == MaterialBooleanOperation::Union { with_state_covered(outer, cancel)? } else { outer };
    crate::boolean::apply_with_outer_control(a, b, operation, outer, cancel)
}

/// 两份已发布闭几何的精确最近点。空集返回 `None`，见证自持。
pub fn distance(
    a: AlgebraicDistanceGeometry<'_>,
    b: AlgebraicDistanceGeometry<'_>,
    outer: u64, cancel: CancellationToken<'_>,
) -> Result<Option<AlgebraicNearestPoints>> {
    let outer = with_state_covered(outer, cancel)?;
    crate::algebraic_distance::nearest_with_outer_control(a, b, cancel, outer)
}

/// 与量测内核使用同一实际地址并集，包括精确孤点所借的子区间。
pub fn distance_covered(a: AlgebraicDistanceGeometry<'_>, b: AlgebraicDistanceGeometry<'_>) -> Result<u64> {
    cosmos_region_boundary_checker::algebraic_distance_borrowed_bytes([a.source(), b.source()])
}

/// 精确比较非负长度和整纳米阈值，并合入上层存储。
pub fn compare_distance(
    result: &AlgebraicNearestPoints,
    threshold: u64,
    outer: u64, cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    let outer = with_state_covered(outer, cancel)?;
    result
        .distance_nm()
        .compare_integer_nm_with_outer_control(threshold, cancel, outer)
}

/// 显式量化区域并交付自持网格投影。
pub fn export_grid(grid: Grid, source: GridGeometry<'_>, outer: u64, cancel: CancellationToken<'_>) -> Result<GridExport> {
    let outer = with_state_covered(outer, cancel)?;
    crate::grid_export::export_with_outer_control(grid, source, cancel, outer)
}

/// 原生区域借用范围，包括位置在 Bridge 槽内的值本体。
pub fn region_bytes(region: &Region) -> Result<u64> {
    region.0.borrowed_bytes()
}

/// 原生支撑借用范围，包括位置在 Bridge 槽内的值本体。
pub fn wire_bytes(wire: &WireSet) -> Result<u64> {
    wire.0.borrowed_bytes()
}

/// 最近点对的冻结数据与共享控制。
pub fn distance_allocation_bytes(result: &AlgebraicNearestPoints) -> u64 {
    result.allocation_bytes()
}

/// 网格投影的冻结数据与共享控制。
pub fn grid_allocation_bytes(result: &GridExport) -> u64 {
    result.allocation_bytes()
}

pub(super) fn with_control(outer: u64, bytes: usize) -> Result<u64> {
    outer
        .checked_add(bytes as u64)
        .ok_or_else(|| crate::Error::new(crate::ErrorCode::RepresentationCapacityExceeded))
}

/// 只有底层准入明确覆盖同一状态时才移交该字节。C 引用控制和对齐仍留在上层账。
fn with_state_covered(outer: u64, cancel: CancellationToken<'_>) -> Result<u64> {
    outer.checked_sub(cancel.borrowed_state_bytes() as u64)
        .ok_or_else(|| crate::Error::new(crate::ErrorCode::InternalInvariantViolation))
}
