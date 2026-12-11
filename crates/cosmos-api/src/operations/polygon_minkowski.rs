use crate::{CancellationToken, CdtInput, Region, Result};
use core::mem::size_of;

/// @brief 两份整纳米线段材料的精确 Minkowski 集合和。
/// @param a,b 每份材料为一个简单外环及严格内孔，`None` 表示空材料。
/// @return 精确自持 Region。所有非空输入须合法，即使另一操作数为空。
/// @note 生成顶点的范围为每轴 ±2 m，子和合并时出现的有理交点保持准确。
pub fn polygon_minkowski_sum(a: Option<CdtInput<'_>>, b: Option<CdtInput<'_>>) -> Result<Region> {
    polygon_minkowski_sum_with_cancel(a, b, CancellationToken::empty())
}

/// @brief 可取消的等价运算。先验证原料，最后一次取消观察在所有暂存退回后。
/// @thread_safety 仅借用原料，成功结果独立。一次同账精确发布。
pub fn polygon_minkowski_sum_with_cancel(
    a: Option<CdtInput<'_>>,
    b: Option<CdtInput<'_>>,
    cancel: CancellationToken<'_>,
) -> Result<Region> {
    let outer = size_of::<(
        [Option<CdtInput<'_>>; 8],
        [CancellationToken<'_>; 4],
        [Result<Region>; 3],
    )>() as u64;
    cosmos_region_boundary_checker::polygon_minkowski_sum([a, b], cancel, outer).map(Region)
}
