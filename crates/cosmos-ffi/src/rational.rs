//! 供平台构造精确输入的定容纯值四则。
use cosmos_api::{
    CancellationToken, ErrorCode, IntegerSign,
    bridge::{
        NaturalCapacity, RationalInputLimbs, RationalRef, RationalWorkspace, add_rational,
        check_rational_input, div_rational, mul_rational, rational_arithmetic_capacity,
        sub_rational,
    },
};
use crate::{
    abi::{MAX_RATIONAL_WORDS as WORDS, Rational, RationalValue},
    status::{ARGUMENT, LIMIT, Result, kernel},
};

const TOKEN: CancellationToken<'static> = CancellationToken::empty();
const WORK: usize = WORDS * 2 + 1;

pub(crate) enum Operation { Add, Subtract, Multiply, Divide }

impl TryFrom<u32> for Operation {
    type Error = u32;

    fn try_from(value: u32) -> Result<Self> {
        match value {
            0 => Ok(Self::Add),
            1 => Ok(Self::Subtract),
            2 => Ok(Self::Multiply),
            3 => Ok(Self::Divide),
            _ => Err(ARGUMENT),
        }
    }
}

/// 以 20 字输入输出域执行四则。K 为最大幅值位数，时间 O(K³)，暂存 O(K) 位。
/// 重借的四个 21 字验证槽可按输入复用，四则的两个结果槽及八个暂存槽各 41 字。
/// 先认定输入规范性并预检算术所需宽度，完成约分后才检查交付宽度。
/// 最终记录正分母、互素、唯一 0/1，未用字为零。除零明确失败。
/// 不分配堆内存，也不使用上下文或共享写状态。上述宽度约束控制路径的定长数值槽。
pub(crate) fn calculate(
    operation: Operation, left: &RationalValue, right: &RationalValue,
) -> Result<RationalValue> {
    let left = checked(left)?;
    let right = checked(right)?;
    if matches!(operation, Operation::Divide) && matches!(right.numerator().sign(), IntegerSign::Zero) {
        return Err(ARGUMENT);
    }
    let capacity = rational_arithmetic_capacity(&left, &right).map_err(kernel)?;
    if capacity.result_capacity().limb_capacity() > WORK
        || capacity.workspace_capacity().limb_capacity() > WORK
    {
        return Err(LIMIT);
    }
    let mut numerator = [0; WORK];
    let mut denominator = [0; WORK];
    let [r0, r1, r2, r3, r4, r5, r6, r7] = &mut [[0; WORK]; 8];
    let workspace = RationalWorkspace { r0, r1, r2, r3, r4, r5, r6, r7 };
    let apply = match operation {
        Operation::Add => add_rational,
        Operation::Subtract => sub_rational,
        Operation::Multiply => mul_rational,
        Operation::Divide => div_rational,
    };
    let value = apply(&left, &right, &mut numerator, &mut denominator, workspace, &capacity, TOKEN)
        .map_err(kernel)?;
    let sign = match value.numerator().sign() {
        IntegerSign::Negative => -1,
        IntegerSign::Zero => 0,
        IntegerSign::Positive => 1,
    };
    let n = value.numerator().magnitude().limbs();
    let d = value.denominator().limbs();
    if n.len() > WORDS || d.len() > WORDS { return Err(LIMIT); }
    let mut out = RationalValue {
        number: Rational { sign, numerator_words: n.len() as u32, denominator_words: d.len() as u32 },
        numerator: [0; WORDS], denominator: [0; WORDS],
    };
    out.numerator[..n.len()].copy_from_slice(n);
    out.denominator[..d.len()].copy_from_slice(d);
    Ok(out)
}

fn checked(value: &RationalValue) -> Result<RationalRef<'_, '_>> {
    let numerator = words(&value.numerator, value.number.numerator_words)?;
    let denominator = words(&value.denominator, value.number.denominator_words)?;
    let sign = match value.number.sign {
        -1 => IntegerSign::Negative,
        0 => IntegerSign::Zero,
        1 => IntegerSign::Positive,
        _ => return Err(ARGUMENT),
    };
    if denominator.is_empty() { return Err(ARGUMENT); }
    let input = RationalInputLimbs { sign, numerator, denominator };
    let capacity = NaturalCapacity::for_max_bits((WORDS * 32) as u64).map_err(kernel)?;
    let scratch_capacity = NaturalCapacity::for_max_bits((WORDS * 32 + 1) as u64).map_err(kernel)?;
    let mut scratch = [0; (WORDS + 1) * 4];
    check_rational_input(input, &mut scratch, &capacity, &scratch_capacity, TOKEN)
        .map_err(|error| match error.code {
            ErrorCode::CandidateRejected | ErrorCode::ContractMismatch => ARGUMENT,
            _ => kernel(error),
        })
}

fn words(data: &[u32; WORDS], count: u32) -> Result<&[u32]> {
    let (part, tail) = data.split_at_checked(count as usize).ok_or(LIMIT)?;
    if tail.iter().any(|&word| word != 0) { return Err(ARGUMENT); }
    Ok(part)
}
