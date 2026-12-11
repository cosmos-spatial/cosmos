//! 正根项的精确换基，先规范比值，再求有理平方根。

use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

use crate::{
    IntegerSign, RationalOperationCapacity, RationalRef, RationalSlot, RationalWorkspace,
    common::observe,
    div_rational, rational_arithmetic_capacity,
    quadratic_workspace::reborrow,
    rational_operation_capacity::arithmetic_bits,
    rational_operation_workspace::check_operation_storage,
    sqrt_rational,
};

/// 为正根内数换基规划一致的四个输出槽和八个通用工作槽。
/// 两个临时比值槽与两个根输出槽各需 f+g+1 位，八个工作槽各需 f+g+2 位，
/// f 和 g 为两个规范有理输入各自的最大分量位数。布局规划 O(1)，无分配。
/// 输入符号由执行入口核对。此容量只报价幅值；调用方另计同时活跃的控制值及输入。
pub fn radical_rebase_capacity(
    source: &RationalRef<'_, '_>,
    target: &RationalRef<'_, '_>,
) -> Result<RationalOperationCapacity> {
    rational_arithmetic_capacity(source, target)
}

/// 若存在正有理 k 使 `sqrt(source) = k * sqrt(target)`，返回其规范值。
/// 两个根内数必须严格为正。各自可为有理平方，此时结果只证明根项的比例。
/// 比值不是有理平方时返回 `None`；先观察取消，非正输入返回 `ContractMismatch`。
/// 所有幅值区均已初始化、相互独占且不与输入重叠。许可或槽长度不足在写前拒绝，
/// 运行错误原传且不发布半值。成功结果只借两个根输出槽，可以立即复用其它工作区。
/// 先将 source/target 规范化为互素正分数，再分别核对两幅值为完全平方。
/// K 为输入分量位数之和，时间 O(K³)，辅助位数 O(K)，无分配和共享状态。
pub fn radical_rebase_factor<'n, 'd>(
    source: &RationalRef<'_, '_>,
    target: &RationalRef<'_, '_>,
    numerator_output: &'n mut [u32],
    denominator_output: &'d mut [u32],
    ratio: RationalSlot<'_>,
    mut workspace: RationalWorkspace<'_>,
    capacity: &RationalOperationCapacity,
    cancel: CancellationToken<'_>,
) -> Result<Option<RationalRef<'n, 'd>>> {
    observe(cancel)?;
    if !matches!(source.numerator().sign(), IntegerSign::Positive)
        || !matches!(target.numerator().sign(), IntegerSign::Positive)
    {
        return Err(Error::new(ErrorCode::ContractMismatch));
    }
    let (result_bits, workspace_bits) = arithmetic_bits(source, target)?;
    check_operation_storage(numerator_output, denominator_output, &workspace, capacity, result_bits, workspace_bits)?;
    // 比值输出预检由除法完成。规范比值最多 R 位，整数根需 ceil(R/2) 位，
    // 根余量槽需 ceil(R/2)+2 位，已由共同许可 R+1 覆盖，其中 R≥3。
    let quotient = div_rational(source, target, ratio.numerator, ratio.denominator,
        reborrow(&mut workspace), capacity, cancel)?;
    sqrt_rational(&quotient, numerator_output, denominator_output, workspace, capacity, cancel)
}
