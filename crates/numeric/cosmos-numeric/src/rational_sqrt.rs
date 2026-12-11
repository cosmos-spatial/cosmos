//! 在八槽工作区中保留两个整数根，再通过已有入口形成规范有理根。
use crate::{
    IntegerSign, RationalRef, RationalOperationCapacity, RationalWorkspace,
    integer_from_parts, natural_sqrt_rem_capacity, normalize_rational,
    rational_normalization_capacity, sqrt_rem_natural, common::observe,
    rational_operation_capacity::sqrt_bits,
    rational_operation_workspace::check_operation_storage,
};
use cosmos_foundation::{CancellationToken, Result};

/// 规范有理数若为完全平方，返回其准确非负规范根；负数/非平方正常返回 None。
/// 互素正分母的 n/d 有有理根，当且仅当 n≥0 且 n、d 的整数根余量都为零。
/// 零返回 Some(0/1)；两输入幅值不写入，不使用浮点或固定宽整数回退。
/// Qn/Qd 与八个初始化槽相互独占且不交输入；先取消，再完整容量/长度预检，
/// 即使负数也不跳过预检。不足为 InternalInvariantViolation，其他底层错误原传。
/// Err/None 不发布有理值；运行中私有槽可变，失败后须结束该路径再开始新调用。
/// 结果仅借 Qn/Qd，不借工作区、输入或容量；成功后八槽立即可复用。
/// K 为输入最大分量位数，含统一约分保守时间 O(K³)，工作 O(K) 位、控制 O(1)。
/// 不申请、无 unsafe 或共享可写状态；工作区独占，取消复用既有原语有界段。
pub fn sqrt_rational<'n, 'd>(
    input: &RationalRef<'_, '_>,
    numerator_output: &'n mut [u32], denominator_output: &'d mut [u32],
    workspace: RationalWorkspace<'_>, capacity: &RationalOperationCapacity,
    cancel: CancellationToken<'_>,
) -> Result<Option<RationalRef<'n, 'd>>> {
    observe(cancel)?;
    let (result_bits, workspace_bits) = sqrt_bits(input)?;
    check_operation_storage(numerator_output, denominator_output, &workspace, capacity, result_bits, workspace_bits)?;
    if matches!(input.numerator().sign(), IntegerSign::Negative) { return Ok(None); }
    let RationalWorkspace { r0, r1, r2, r3, r4, r5, r6, r7 } = workspace;
    let n = input.numerator().magnitude();
    let d = input.denominator();
    let (nc, nr, nt) = natural_sqrt_rem_capacity(n)?;
    let (nroot, nrem) = sqrt_rem_natural(n, r0, &mut *r2, &mut *r3, &nc, &nr, &nt, cancel)?;
    if !nrem.limbs().is_empty() { return Ok(None); }
    // 第一次余量借用在此结束；R0 的根仍独立保活，R2/R3 顺序复用。
    let (dc, dr, dt) = natural_sqrt_rem_capacity(d)?;
    let (droot, drem) = sqrt_rem_natural(d, r1, r2, r3, &dc, &dr, &dt, cancel)?;
    if !drem.limbs().is_empty() { return Ok(None); }
    let sign = if nroot.limbs().is_empty() { IntegerSign::Zero } else { IntegerSign::Positive };
    let numerator = integer_from_parts(sign, nroot, cancel)?;
    let denominator = integer_from_parts(IntegerSign::Positive, droot, cancel)?;
    let (nc, dc, gc, sc) = rational_normalization_capacity(&numerator, &denominator)?;
    let result = normalize_rational(&numerator, &denominator, numerator_output, denominator_output,
        r4, r5, r6, r7, &nc, &dc, &gc, &sc, cancel)?;
    Ok(Some(result))
}
