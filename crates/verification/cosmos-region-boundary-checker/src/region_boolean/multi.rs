use super::{
    CancellationToken, Error, ErrorCode, Execution, LineArc, MaterialBooleanOperation, PublishedRegion, Result,
    WORKING_SET_LIMIT, control::dimension_control_bytes, invariant, is_clean_entry,
};
use crate::error::{capacity_error, observe, require};
use cosmos_runtime::ResourceLedger;
use core::mem::size_of;

mod input;
mod solve;
#[cfg(test)]
mod tests;

/// @brief 批量求已发布闭区域的二维正则并、全交或对称差。
/// @pre 输入迭代器在同步调用中保持同一顺序和同一已发布对象。输入借用目录和外层控制已报价。
/// @post 每个不同发布对象只投影一次，出现重数逐项计入，物理载荷借用去重。
/// 空族并及异或为空，空族全交和差拒绝。
/// @complexity M 个出现的地址目录排序 O(M log(M+1))，其他归入实际唯一输入的单次排列、
/// 逐面覆盖数、规范边界和冻结检查。原生乱序借用上界超预算时，无动态申请后备最多
/// 以 128 个不同持有者为一批计算真实并集，超限即结束。
/// @thread_safety 输入只读，调用私有暂存。最后取消裁决后一次发布。
pub fn boolean_many_published_regions<'a>(
    inputs: impl ExactSizeIterator<Item = &'a PublishedRegion> + Clone, operation: MaterialBooleanOperation,
    cancel: CancellationToken<'_>, input_bytes: u64, outer_control: u64,
) -> Result<PublishedRegion> {
    many(inputs, operation, cancel, input_bytes, outer_control, None)
}

/// 库内 Bridge 接线。outer_control 包含全部已核驻留，covered 是其中须移交给
/// 执行账借用的实际区域物理申请和对象本体。真实覆盖核实前不扣除驻留。
pub fn boolean_many_published_regions_with_covered<'a>(
    inputs: impl ExactSizeIterator<Item = &'a PublishedRegion> + Clone, operation: MaterialBooleanOperation,
    cancel: CancellationToken<'_>, input_bytes: u64, outer_control: u64, covered: u64,
) -> Result<PublishedRegion> {
    many(inputs, operation, cancel, input_bytes, outer_control, Some(covered))
}

fn many<'a>(
    inputs: impl ExactSizeIterator<Item = &'a PublishedRegion> + Clone, operation: MaterialBooleanOperation,
    cancel: CancellationToken<'_>, input_bytes: u64, outer_control: u64, covered: Option<u64>,
) -> Result<PublishedRegion> {
    observe(cancel)?;
    let count = inputs.len();
    if operation == MaterialBooleanOperation::Difference
        || (operation == MaterialBooleanOperation::Intersection && count == 0)
    {
        return Err(Error::new(ErrorCode::ContractMismatch));
    }
    apply(inputs.map(move |input| (operation, input)), count, Some(operation), cancel, input_bytes, outer_control, covered)
}

/// @brief 以种子开始执行有序二维正则布尔链，单次建立所有实际唯一输入的共同排列。
/// @pre 指令迭代器在同步调用中保持相同成员及顺序，差的左侧是累计材料。
/// @post 只移交最后的精确、已核自持区域。空指令链保留种子的几何。
/// @complexity 除一次排列和最终冻结，指令数 M、真面数 F、子边数 E、来源数 S、
/// 对偶树边展开命中数 J 贡献 O(M+F+E+S+J log(M+1)) 时间，另计地址和闭路槽排序。
/// @thread_safety 借用、准备、构造和冻结按其实际共存范围计量。取消或失败无中间发布。
pub fn evaluate_published_region_chain<'a>(
    seed: &'a PublishedRegion,
    operations: impl ExactSizeIterator<Item = (MaterialBooleanOperation, &'a PublishedRegion)> + Clone,
    cancel: CancellationToken<'_>, input_bytes: u64, outer_control: u64,
) -> Result<PublishedRegion> {
    chain(seed, operations, cancel, input_bytes, outer_control, None)
}

/// 库内 Bridge 接线。准备账采用全部驻留，covered 记其中已登记的区域源并含种子。
/// 执行账仅在目录核实后按实际借用移交相应驻留费用。
pub fn evaluate_published_region_chain_with_covered<'a>(
    seed: &'a PublishedRegion,
    operations: impl ExactSizeIterator<Item = (MaterialBooleanOperation, &'a PublishedRegion)> + Clone,
    cancel: CancellationToken<'_>, input_bytes: u64, outer_control: u64, covered: u64,
) -> Result<PublishedRegion> {
    chain(seed, operations, cancel, input_bytes, outer_control, Some(covered))
}

fn chain<'a>(
    seed: &'a PublishedRegion,
    operations: impl ExactSizeIterator<Item = (MaterialBooleanOperation, &'a PublishedRegion)> + Clone,
    cancel: CancellationToken<'_>, input_bytes: u64, outer_control: u64, covered: Option<u64>,
) -> Result<PublishedRegion> {
    observe(cancel)?;
    let count = operations.len().checked_add(1).ok_or_else(capacity_error)?;
    let inputs = core::iter::once((MaterialBooleanOperation::Union, seed)).chain(operations);
    apply(inputs, count, None, cancel, input_bytes, outer_control, covered)
}

fn control_bytes(outer_control: u64) -> Result<u64> {
    let local = size_of::<(
        [Execution<'_, '_>; 4], [Result<PublishedRegion>; 3], [Result<super::PreparedRegion<'_>>; 4],
        [ResourceLedger; 2], [CancellationToken<'_>; 8], [Option<MaterialBooleanOperation>; 4],
        [u64; 14], [usize; 16], [Result<()>; 5],
    )>() as u64;
    [local, input::control_bytes(), solve::control_bytes()?, outer_control]
        .into_iter().try_fold(dimension_control_bytes()?, |total, value| total.checked_add(value).ok_or_else(capacity_error))
}

fn apply<'a>(
    inputs: impl Iterator<Item = (MaterialBooleanOperation, &'a PublishedRegion)> + Clone,
    count: usize, operation: Option<MaterialBooleanOperation>, cancel: CancellationToken<'_>,
    input_bytes: u64, outer_control: u64, covered: Option<u64>,
) -> Result<PublishedRegion> {
    let transfer = covered.unwrap_or(0);
    require(transfer <= outer_control)?;
    let iterator = (core::mem::size_of_val(&inputs) as u64).checked_mul(6).ok_or_else(capacity_error)?;
    let fixed = control_bytes(outer_control.checked_add(iterator).ok_or_else(capacity_error)?)?;
    let borrowed = input::measure(inputs.clone(), count, input_bytes, covered, fixed, WORKING_SET_LIMIT, cancel)?;
    let execution = fixed.checked_sub(transfer).ok_or_else(capacity_error)?;
    let ledger = ResourceLedger::new(borrowed, execution, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
    run(inputs, count, operation, input_bytes, &ledger, cancel, || {})
}

fn run<'a>(
    inputs: impl Iterator<Item = (MaterialBooleanOperation, &'a PublishedRegion)> + Clone,
    count: usize, operation: Option<MaterialBooleanOperation>, input_bytes: u64,
    ledger: &ResourceLedger, cancel: CancellationToken<'_>, before_commit: impl FnOnce(),
) -> Result<PublishedRegion> {
    let entry = observe(cancel);
    if !is_clean_entry(ledger) { entry?; return Err(invariant()); }
    let execute = Execution { ledger, cancel, domain: LineArc };
    let result = entry.and_then(|()| {
        execute.with_unique_program(inputs, count, operation, input_bytes, |faces, embedding, roles, role_count, program| {
            execute.prepare_program(faces, embedding, roles, role_count, program)
        })
    }).and_then(|prepared| {
        before_commit();
        prepared.finish(cancel)
    });
    if result.is_err() { ledger.seal()?; }
    result
}
