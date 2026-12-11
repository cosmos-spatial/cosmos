//! 在调用方输出和八槽工作区上执行规范有理四则。
use crate::{
    IntegerSign, RationalRef, RationalOperationCapacity, RationalWorkspace,
    integer_from_parts, mul_natural, natural_mul_capacity, normalize_rational,
    rational_normalization_capacity, common::observe,
    rational_arithmetic_operation::ArithmeticOperation,
    rational::word_arithmetic,
    rational_operation_capacity::arithmetic_bits,
    rational_operation_workspace::check_operation_storage,
    rational_sum::{negate, signed_sum},
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

/// 精确返回 left+right，分母严格正、互素，零唯一 0/1。
/// 输入只读且可别名；Qn/Qd 与八个初始化工作槽相互独占且不交活输入。
/// 先取消、再核共同容量/完整长度，之后的错误原传且不返回半值；输入始终保持。
/// 写前拒绝容量不足为 InternalInvariantViolation；运行取消时私有输出/工作槽可变。
/// 结果仅借 Qn/Qd，成功后工作区立即可复用；失败须结束本次路径再重新调用。
/// K 为 f+g+1 位上界，含约分保守时间 O(K³)、工作 O(K) 位、控制 O(1)。
/// 不分配、无 unsafe/共享写；调用期间工作区独占，取消沿既有有界段传播。
pub fn add_rational<'n, 'd>(
    left: &RationalRef<'_, '_>, right: &RationalRef<'_, '_>,
    numerator_output: &'n mut [u32], denominator_output: &'d mut [u32],
    workspace: RationalWorkspace<'_>, capacity: &RationalOperationCapacity,
    cancel: CancellationToken<'_>,
) -> Result<RationalRef<'n, 'd>> {
    arithmetic(left, right, numerator_output, denominator_output, workspace, capacity, ArithmeticOperation::Add, cancel)
}

/// 精确返回 left−right；初始化、失败、寿命、复杂度及并发合同同 `add_rational`。
/// 右分子的符号取反后准确裁决交叉积，允许相消为唯一规范零；无近似或输入写入。
pub fn sub_rational<'n, 'd>(
    left: &RationalRef<'_, '_>, right: &RationalRef<'_, '_>,
    numerator_output: &'n mut [u32], denominator_output: &'d mut [u32],
    workspace: RationalWorkspace<'_>, capacity: &RationalOperationCapacity,
    cancel: CancellationToken<'_>,
) -> Result<RationalRef<'n, 'd>> {
    arithmetic(left, right, numerator_output, denominator_output, workspace, capacity, ArithmeticOperation::Subtract, cancel)
}

/// 精确返回 left×right；初始化、失败、寿命、复杂度及并发合同同 `add_rational`。
/// 可将同一只读输入传两次计算平方；零乘积仍预检后规范化，不隐式分配。
pub fn mul_rational<'n, 'd>(
    left: &RationalRef<'_, '_>, right: &RationalRef<'_, '_>,
    numerator_output: &'n mut [u32], denominator_output: &'d mut [u32],
    workspace: RationalWorkspace<'_>, capacity: &RationalOperationCapacity,
    cancel: CancellationToken<'_>,
) -> Result<RationalRef<'n, 'd>> {
    arithmetic(left, right, numerator_output, denominator_output, workspace, capacity, ArithmeticOperation::Multiply, cancel)
}

/// 精确返回 left/right；初始化、失败、寿命、复杂度及并发合同同 `add_rational`。
/// 非零 right 是库内前件；取消优先，随后除零以原 InternalInvariantViolation 拒绝，
/// 不写任何槽。除数符号进入结果分子，分母始终正；不把前件错误转成空值。
pub fn div_rational<'n, 'd>(
    left: &RationalRef<'_, '_>, right: &RationalRef<'_, '_>,
    numerator_output: &'n mut [u32], denominator_output: &'d mut [u32],
    workspace: RationalWorkspace<'_>, capacity: &RationalOperationCapacity,
    cancel: CancellationToken<'_>,
) -> Result<RationalRef<'n, 'd>> {
    arithmetic(left, right, numerator_output, denominator_output, workspace, capacity, ArithmeticOperation::Divide, cancel)
}

fn arithmetic<'n, 'd>(
    left: &RationalRef<'_, '_>, right: &RationalRef<'_, '_>,
    numerator_output: &'n mut [u32], denominator_output: &'d mut [u32],
    workspace: RationalWorkspace<'_>, capacity: &RationalOperationCapacity,
    operation: ArithmeticOperation, cancel: CancellationToken<'_>,
) -> Result<RationalRef<'n, 'd>> {
    observe(cancel)?;
    let divide = matches!(operation, ArithmeticOperation::Divide);
    if divide && matches!(right.numerator().sign(), IntegerSign::Zero) {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let (result_bits, workspace_bits) = arithmetic_bits(left, right)?;
    check_operation_storage(numerator_output, denominator_output, &workspace, capacity, result_bits, workspace_bits)?;
    if result_bits <= u64::from(u128::BITS) {
        return word_arithmetic::apply(left, right, numerator_output, denominator_output, operation, cancel);
    }
    let RationalWorkspace { r0, r1, r2, r3, r4, r5, r6, r7 } = workspace;
    let ln = left.numerator().magnitude();
    let rn = right.numerator().magnitude();
    let ld = left.denominator();
    let rd = right.denominator();
    let ls = left.numerator().sign();
    let rs = right.numerator().sign();

    // R2/R3 在统一约分完成前保持只读；四个 gcd 槽与其及输出分离。
    let (sign, numerator, denominator) = match operation {
        ArithmeticOperation::Add | ArithmeticOperation::Subtract => {
            let c0 = natural_mul_capacity(ln, rd)?;
            let c1 = natural_mul_capacity(rn, ld)?;
            let first = mul_natural(ln, rd, r0, &c0, cancel)?;
            let second = mul_natural(rn, ld, r1, &c1, cancel)?;
            let right_sign = if matches!(operation, ArithmeticOperation::Subtract) { negate(rs) } else { rs };
            let (sign, numerator) = signed_sum(&first, ls, &second, right_sign, r2, cancel)?;
            let dc = natural_mul_capacity(ld, rd)?;
            let denominator = mul_natural(ld, rd, r3, &dc, cancel)?;
            (sign, numerator, denominator)
        }
        ArithmeticOperation::Multiply | ArithmeticOperation::Divide => {
            let (nright, dright) = if divide { (rd, rn) } else { (rn, rd) };
            let nc = natural_mul_capacity(ln, nright)?;
            let dc = natural_mul_capacity(ld, dright)?;
            let numerator = mul_natural(ln, nright, r2, &nc, cancel)?;
            let denominator = mul_natural(ld, dright, r3, &dc, cancel)?;
            let sign = match (ls, rs) {
                (IntegerSign::Zero, _) | (_, IntegerSign::Zero) => IntegerSign::Zero,
                (IntegerSign::Positive, IntegerSign::Positive) | (IntegerSign::Negative, IntegerSign::Negative) => IntegerSign::Positive,
                _ => IntegerSign::Negative,
            };
            (sign, numerator, denominator)
        }
    };
    let numerator = integer_from_parts(sign, numerator, cancel)?;
    let denominator = integer_from_parts(IntegerSign::Positive, denominator, cancel)?;
    let (nc, dc, gc, sc) = rational_normalization_capacity(&numerator, &denominator)?;
    normalize_rational(&numerator, &denominator, numerator_output, denominator_output,
        r4, r5, r6, r7, &nc, &dc, &gc, &sc, cancel)
}
