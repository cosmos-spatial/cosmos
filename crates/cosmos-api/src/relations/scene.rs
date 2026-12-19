//! 同一批已发布材料的静态邻域、九格关系与多规则检查。
use crate::{CancellationToken, RegionRef, Result};
use core::mem::{size_of, size_of_val};
pub use cosmos_region_boundary_checker::scene::{ScenePair, SceneReport, SceneRequirement, SceneRule};

/// 本次输入中的独立对象。标识由应用给出，同批唯一。不同标识允许引用相同的几何。
#[derive(Clone, Copy)]
pub struct SceneObject<'a> {
    pub id: u64,
    pub material: RegionRef<'a>,
}

/// @brief 查询全部半径内邻居、全部指定对及全批违规。原号为切片中的零基位置。
/// @pre 同一精确平面，半径和规则限值均为整纳米。对象与规则数各至多 u32::MAX。
/// 指定对不得自配。包覆和严格内含必须指定有向对。零距离允许相切、相交和包含。
/// @post 每对只列一次。按升序原号解释矩阵和精确点对，规则保留原方向。
/// 空材料无邻居，净距下限真。空内件允许含界包覆，严格内含要求非空。
/// @complexity 常规建序 O((N+Q+B) log(N+Q+B+2))，分别为对象、规则和相交盒对。
/// 另计逐片包围、候选的实际排列与距离、适用规则和位长。稠密时 B 可达 N(N−1)/2。
/// @thread_safety 同步借读，结果自持。身份冲突、容量、预算或核验失败无部分结果。
pub fn query_scene(objects: &[SceneObject<'_>], rules: &[SceneRule], radius_nm: u64) -> Result<SceneReport> {
    query_scene_with_cancel(objects, rules, radius_nm, CancellationToken::empty())
}

/// 可取消的静态场景查询。在临时数据归还之后观察提交取消。
pub fn query_scene_with_cancel(
    objects: &[SceneObject<'_>], rules: &[SceneRule], radius_nm: u64, cancel: CancellationToken<'_>,
) -> Result<SceneReport> {
    query_with_outer(objects, rules, radius_nm, cancel, 0)
}

/// 桥接传入源表、已占存储与控制。转换表的有效前缀在本层登记。
pub(crate) fn query_with_outer(
    objects: &[SceneObject<'_>], rules: &[SceneRule], radius_nm: u64, cancel: CancellationToken<'_>, outer: u64,
) -> Result<SceneReport> {
    let fixed = size_of::<(
        [&[SceneObject<'_>]; 5], [&[SceneRule]; 5], [CancellationToken<'_>; 5],
        [Result<SceneReport>; 5], [u64; 12], [SceneObject<'_>; 4],
    )>();
    cosmos_region_boundary_checker::scene::query(
        objects.iter().map(|obj| (obj.id, obj.material.published())), rules, radius_nm,
        cancel, size_of_val(objects) as u64, crate::bridge::with_control(outer, fixed)?,
    )
}
