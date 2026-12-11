use crate::{CancellationToken, Region, Result};
use cosmos_region_boundary_checker::{
    PublishedRegion, boolean_many_published_regions, evaluate_published_region_chain,
};
use core::mem::{size_of, size_of_val};

pub use cosmos_region_boundary_checker::MaterialBooleanOperation as RegionBooleanOperation;

/// 对当前材料执行一次有序正则布尔。区域为当前步骤的右操作数。
pub struct RegionInstruction<'a> {
    pub operation: RegionBooleanOperation,
    pub operand: &'a Region,
}

/// 求全部闭区域的二维正则并集。空族得到空区域，重复输入参与各自逻辑位置。
pub fn unite_regions(inputs: &[&Region]) -> Result<Region> {
    unite_regions_with_cancel(inputs, CancellationToken::empty())
}

/// 可取消的多区域并集。
pub fn unite_regions_with_cancel(inputs: &[&Region], cancel: CancellationToken<'_>) -> Result<Region> {
    apply(inputs, RegionBooleanOperation::Union, cancel)
}

/// 求至少一份闭区域的二维正则全交。仅共边或共点即为空，空族返回合同错误。
pub fn intersect_regions(inputs: &[&Region]) -> Result<Region> {
    intersect_regions_with_cancel(inputs, CancellationToken::empty())
}

/// 可取消的多区域全交。
pub fn intersect_regions_with_cancel(inputs: &[&Region], cancel: CancellationToken<'_>) -> Result<Region> {
    apply(inputs, RegionBooleanOperation::Intersection, cancel)
}

/// 取被奇数个操作数覆盖的开面并形成二维正则结果。空族得到空区域。
pub fn symmetric_difference_regions(inputs: &[&Region]) -> Result<Region> {
    symmetric_difference_regions_with_cancel(inputs, CancellationToken::empty())
}

/// 可取消的多区域对称差。
pub fn symmetric_difference_regions_with_cancel(inputs: &[&Region], cancel: CancellationToken<'_>) -> Result<Region> {
    apply(inputs, RegionBooleanOperation::SymmetricDifference, cancel)
}

fn apply(
    inputs: &[&Region], operation: RegionBooleanOperation, cancel: CancellationToken<'_>,
) -> Result<Region> {
    let fixed = size_of::<(
        [&[&Region]; 4], [RegionBooleanOperation; 3], [CancellationToken<'_>; 3],
        [Result<Region>; 2], [Result<PublishedRegion>; 2], [usize; 4],
    )>() as u64;
    boolean_many_published_regions(inputs.iter().map(|region| &region.0), operation, cancel,
        size_of_val(inputs) as u64, fixed).map(Region)
}

/// 从种子区域开始按给定顺序执行二维正则布尔，只发布最后的结果。空指令链保留种子的几何。
pub fn evaluate_region_chain(seed: &Region, instructions: &[RegionInstruction<'_>]) -> Result<Region> {
    evaluate_region_chain_with_cancel(seed, instructions, CancellationToken::empty())
}

/// @brief 可取消的有序区域布尔链。两侧操作数保持各自角色，差始终为当前材料减右操作数。
/// @pre 种子与所有右操作数使用同一坐标系，调用中只读。允许空集、孔、解析弧及精确二次端点。
/// @post 在同一真实面批次选择最终材料，只交付一个自持 Region。释放所有暂存后才观察
/// 最终取消并移交。资源、取消或精确检查错误保持原类别。
/// @thread_safety 同步借用，使用调用私有账目及工作区。
pub fn evaluate_region_chain_with_cancel(
    seed: &Region, instructions: &[RegionInstruction<'_>], cancel: CancellationToken<'_>,
) -> Result<Region> {
    let fixed = size_of::<(
        [&Region; 3], [&[RegionInstruction<'_>]; 4], [CancellationToken<'_>; 3],
        [Result<Region>; 2], [Result<PublishedRegion>; 2], [usize; 4],
    )>() as u64;
    evaluate_published_region_chain(&seed.0, instructions.iter().map(|step| (step.operation, &step.operand.0)),
        cancel, size_of_val(instructions) as u64, fixed).map(Region)
}
