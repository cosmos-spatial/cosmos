use crate::{CancellationToken, Result, RoundSupport};
use core::mem::size_of;
pub use cosmos_region_boundary_checker::{RoundSupportComponents, RoundSupportConnectivity};

/// 按闭材料并集的连通分量给原图元分组，返回每个分量的一棵接触生成树。
pub fn round_support_components(input: &[RoundSupport]) -> Result<RoundSupportComponents> {
    round_support_components_with_cancel(input, CancellationToken::empty())
}

/// @brief 一批点、直段、圆弧或整圆周各自按给定直径加宽，闭材料相切即可连通。
/// @pre 同一坐标系，原始数量不超过 u32::MAX。零直径为空材料，仍校验支撑。
/// @post 组代表为本组最小零基原号。独立出现保留，孤立材料单独成组。失败无部分结果。
/// 结果描述几何接触，不判定正面积交、网络归属或电气导通。
/// @complexity N 个原图元，B 个展开的有序闭盒对，O((N+B) log(N+1)) 时间，
/// O(N) 存储和按需借用的有界数值区。全部盒重叠时 B 可达 N²。
/// @thread_safety 同步只读，单次调用独占暂存。结果自持，输入无需保持至结果释放。
pub fn round_support_components_with_cancel(
    input: &[RoundSupport], cancel: CancellationToken<'_>,
) -> Result<RoundSupportComponents> {
    let outer = size_of::<(
        [&[RoundSupport]; 3], [u64; 3], [CancellationToken<'_>; 3], [Result<RoundSupportComponents>; 3],
    )>() as u64;
    cosmos_region_boundary_checker::publish_round_support_components(input, cancel, outer)
}

/// 对各材料先取并集，再按并集内部的连通分量返回原图元分组和接触见证。
pub fn round_support_interior_components(input: &[RoundSupport]) -> Result<RoundSupportComponents> {
    round_support_interior_components_with_cancel(input, CancellationToken::empty())
}

/// @brief 按材料并集的内部连通分组。单点相切不足以连接两组，完整侧边接触可以连通。
/// @pre 每项与 round_support_components 的坐标、原号和直径要求相同，零直径仍校验。
/// @post 每个非空原号按自身内部所在分量分组。组代表为最小原号，每条见证边
/// 均具有公共非零曲段或公共面积。孔、无界外部及电气规则不参与。失败无部分结果。
/// @complexity N 个原图元，B 个实际展开的有序盒对，时间 O((N+B) log(N+1))，
/// 存储 O(N) 加按需暂存的有界数值区，最坏 B 可达 N²。
/// @thread_safety 单次调用独占数值区，结果自持，返回后可释放输入。
pub fn round_support_interior_components_with_cancel(
    input: &[RoundSupport], cancel: CancellationToken<'_>,
) -> Result<RoundSupportComponents> {
    let outer = size_of::<(
        [&[RoundSupport]; 3], [u64; 3], [CancellationToken<'_>; 3], [Result<RoundSupportComponents>; 3],
    )>() as u64;
    cosmos_region_boundary_checker::publish_round_support_interior_components(input, cancel, outer)
}
