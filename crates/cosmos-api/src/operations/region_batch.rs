use crate::{CancellationToken, Region, Result};
use cosmos_region_boundary_checker::{
    PublishedRegion, boolean_many_published_regions, evaluate_published_region_chain,
};
use core::mem::{size_of, size_of_val};

pub use cosmos_region_boundary_checker::MaterialBooleanOperation as RegionBooleanOperation;

pub use cosmos_region_boundary_checker::RegionCoverage;

/// 选取指定覆盖层数的开面并对它们的并取闭包。普通区域与代数区域可混合。
/// 只在边界相接的材料不会增加接触处的二维重叠。每个输入位置单独计层。
pub fn region_coverage(inputs: &[crate::RegionRef<'_>], rule: RegionCoverage) -> Result<crate::AlgebraicRegion> {
    region_coverage_with_cancel(inputs, rule, CancellationToken::empty())
}

/// @brief 一次精确排列计算混合区域的二维正则覆盖结果。空族得到空区域。
/// @pre 同一坐标系。两种阈值均须为正，零会选中无界面，返回 ContractMismatch。
/// @post 超过输入数的阈值选空。保留精确线弧，释放输入后仍可读并继续运算。
/// 取消、容量、预算和精确计算或检查失败时不交付部分结果。
/// @complexity 除目录排序外，按各不同持有者的单调片、闭盒候选、真实事件与位长计。
/// @thread_safety 同步只读，每次调用独占工作区。取消在交付前再次检查。
pub fn region_coverage_with_cancel(
    inputs: &[crate::RegionRef<'_>], rule: RegionCoverage, cancel: CancellationToken<'_>,
) -> Result<crate::AlgebraicRegion> {
    coverage_with_outer(inputs, rule, cancel, 0)
}

/// 已移交全部有效输入和取消状态，外层只保留未在内核重计的驻留。
pub(crate) fn coverage_with_outer(
    inputs: &[crate::RegionRef<'_>], rule: RegionCoverage, cancel: CancellationToken<'_>, outer: u64,
) -> Result<crate::AlgebraicRegion> {
    use cosmos_region_boundary_checker::{PublishedAlgebraicRegion, published_region_coverage};
    let fixed = size_of::<(
        [&[crate::RegionRef<'_>]; 4], [RegionCoverage; 3], [CancellationToken<'_>; 3],
        [Result<crate::AlgebraicRegion>; 2], [Result<PublishedAlgebraicRegion>; 2], [usize; 4],
    )>();
    let fixed = crate::bridge::with_control(outer, fixed)?;
    published_region_coverage(inputs.iter().copied().map(crate::RegionRef::published), rule, cancel,
        size_of_val(inputs) as u64, fixed).map(crate::AlgebraicRegion)
}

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

/// 有序混合布尔链的一步。差集按当前材料减去本步右操作数。
#[derive(Clone, Copy)]
pub struct MixedRegionInstruction<'a> {
    pub operation: RegionBooleanOperation,
    pub operand: crate::RegionRef<'a>,
}

/// 在同一排列上依次组合普通及代数区域。空链保留种子的几何。
pub fn evaluate_mixed_region_chain<'a>(
    seed: impl Into<crate::RegionRef<'a>>, instructions: &[MixedRegionInstruction<'a>],
) -> Result<crate::AlgebraicRegion> {
    evaluate_mixed_region_chain_with_cancel(seed, instructions, CancellationToken::empty())
}

/// @brief 按输入次序执行二维正则布尔，只发布最后的代数材料。
/// @pre 同一坐标系，操作数已发布，重复和空操作数逐位置解释。
/// @post 保留精确线弧，纯接触不单独成面。取消、容量、预算或核验失败无部分结果。
/// @complexity 一次完整排列。除排列、实际锚点穿越及发布成本外，每次穿越所涉及的
/// 每个指令位置按指令数的对数更新。工作集按实际经过、位置和候选计。
/// @thread_safety 同步调用，输入只读，独占账目和暂存，成功结果自持。
pub fn evaluate_mixed_region_chain_with_cancel<'a>(
    seed: impl Into<crate::RegionRef<'a>>, instructions: &[MixedRegionInstruction<'a>], cancel: CancellationToken<'_>,
) -> Result<crate::AlgebraicRegion> {
    mixed_chain_with_outer(seed, instructions, cancel, 0)
}

/// 共享同一条原序投影和准入路径。outer 只保留本层以下不再计入的外部驻留。
pub(crate) fn mixed_chain_with_outer<'a>(
    seed: impl Into<crate::RegionRef<'a>>, instructions: &[MixedRegionInstruction<'a>],
    cancel: CancellationToken<'_>, outer: u64,
) -> Result<crate::AlgebraicRegion> {
    use cosmos_region_boundary_checker::{PublishedAlgebraicRegion, evaluate_published_mixed_chain};
    let ordered = mixed_inputs(seed, instructions, cancel)?;
    let fixed = size_of::<(
        [crate::RegionRef<'_>; 4], [MixedRegionInstruction<'_>; 3], [&[MixedRegionInstruction<'_>]; 4],
        [CancellationToken<'_>; 4], [Result<crate::AlgebraicRegion>; 3], [Result<PublishedAlgebraicRegion>; 2],
        [usize; 8],
    )>();
    let fixed = crate::bridge::with_control(outer, fixed)?;
    evaluate_published_mixed_chain(ordered, cancel, size_of_val(instructions) as u64, fixed)
        .map(crate::AlgebraicRegion)
}

/// 普通返回与追溯返回共用同一输入次序。先受理入口取消，再转换种子及检查长度。
pub(super) fn mixed_inputs<'a>(
    seed: impl Into<crate::RegionRef<'a>>, instructions: &[MixedRegionInstruction<'a>], cancel: CancellationToken<'_>,
) -> Result<impl ExactSizeIterator<Item = (RegionBooleanOperation, cosmos_region_boundary_checker::PublishedRegionRef<'a>)> + Clone> {
    if cancel.is_cancelled() {
        return Err(crate::Error {
            code: crate::ErrorCode::Cancelled, stage: Some(crate::ErrorStage::InputValidation), input_index: None,
        });
    }
    let seed = seed.into();
    let count = instructions.len().checked_add(1)
        .ok_or_else(|| crate::Error::new(crate::ErrorCode::RepresentationCapacityExceeded))?;
    let ordered = (0..count).map(move |i| {
        if i == 0 { (RegionBooleanOperation::Union, seed.published()) }
        else {
            let next = instructions[i - 1];
            (next.operation, next.operand.published())
        }
    });
    Ok(ordered)
}
