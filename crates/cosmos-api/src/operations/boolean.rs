use crate::{Region, Result};
use cosmos_foundation::CancellationToken;
use cosmos_region_boundary_checker::{
    MaterialBooleanOperation::{self, Difference, Intersection, SymmetricDifference, Union},
    boolean_published_regions_with_outer_control,
};

/// 构造并独立检查两份区域的正则并集。相接的内部开面合并，无面积的点接触保持边界拓扑。
pub fn unite(a: &Region, b: &Region) -> Result<Region> {
    apply(a, b, Union)
}

/// 构造并独立检查两份区域的正则交集。仅共享点或边时返回空区域。
pub fn intersect(a: &Region, b: &Region) -> Result<Region> {
    apply(a, b, Intersection)
}

/// 构造并独立检查正则差集 A − B，包含新生孔壁。
pub fn difference(a: &Region, b: &Region) -> Result<Region> {
    apply(a, b, Difference)
}

/// 构造并独立检查两份区域的正则对称差。
///
/// 在一次精确共同排列中取恰属一份输入的开面并形成闭包。成功结果自持，
/// 精确端点和载体可用于下一次运算。容量、资源和独立检查失败由原调用返回。
pub fn symmetric_difference(a: &Region, b: &Region) -> Result<Region> {
    apply(a, b, SymmetricDifference)
}

fn apply(a: &Region, b: &Region, operation: MaterialBooleanOperation) -> Result<Region> {
    apply_with_outer_control(a, b, operation, 0, CancellationToken::empty())
}

/// 双区域布尔的统一通道。上层提供尚未计入的受控存储。
pub(crate) fn apply_with_outer_control(
    a: &Region, b: &Region, operation: MaterialBooleanOperation, outer: u64, cancel: CancellationToken<'_>,
) -> Result<Region> {
    // 区域载荷由原入口计费。上层只保留参数与结果的定长移交槽。
    let control = core::mem::size_of::<(
        [[&Region; 2]; 2], MaterialBooleanOperation, [Result<Region>; 2], u64, CancellationToken<'_>,
    )>();
    let fixed = crate::bridge::with_control(outer, control)?;
    boolean_published_regions_with_outer_control(&a.0, &b.0, operation, cancel, fixed)
        .map(Region)
}
