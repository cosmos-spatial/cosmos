//! 完整预检后，使用有限幅值求值和约分。

use core::cmp::Ordering;

use cosmos_foundation::{CancellationToken, Result};

use crate::{
    IntegerSign, RationalRef, common::observe, gcd_short::finish_short, integer_from_parts,
    natural_from_canonical_limbs, rational_arithmetic_operation::ArithmeticOperation,
    rational_sum::negate,
};

/// 入口已核除数、输出与全部八槽。f、g 为原操作数各规范分量最大位长，
/// f+g+1≤128。每个交叉积严格小于 2^(f+g)，同号相加严格小于 2^128。
/// 独立符号支持无符号幅值的最高位。每轮约分可取消，保留未用尾部和八槽。
/// 成功交付规范有理数，结果只借两个输出。时间 O(t)，t 为有界 Euclid 轮数，
/// 其余工作至多读写四字。辅助空间 O(1)，无分配或共享写。
pub(crate) fn apply<'n, 'd>(
    left: &RationalRef<'_, '_>, right: &RationalRef<'_, '_>,
    numerator_output: &'n mut [u32], denominator_output: &'d mut [u32],
    op: ArithmeticOperation, cancel: CancellationToken<'_>,
) -> Result<RationalRef<'n, 'd>> {
    let a = load(left.numerator().magnitude().limbs());
    let b = load(left.denominator().limbs());
    let c = load(right.numerator().magnitude().limbs());
    let d = load(right.denominator().limbs());
    let ls = left.numerator().sign();
    let rs = right.numerator().sign();
    let (sign, mut numerator, mut denominator) = match op {
        ArithmeticOperation::Add | ArithmeticOperation::Subtract => {
            let right_sign = if matches!(op, ArithmeticOperation::Subtract) { negate(rs) } else { rs };
            let (sign, sum) = signed_add(ls, a * d, right_sign, c * b);
            (sign, sum, b * d)
        }
        ArithmeticOperation::Multiply => (product_sign(ls, rs), a * c, b * d),
        ArithmeticOperation::Divide => (product_sign(ls, rs), a * d, b * c),
    };
    if numerator == 0 {
        denominator = 1;
    } else if numerator != 1 && denominator != 1 {
        let divisor = gcd(numerator, denominator, cancel)?;
        if divisor != 1 {
            numerator /= divisor;
            denominator /= divisor;
        }
    }
    let n = finish_short(numerator, numerator_output, cancel)?;
    let d = finish_short(denominator, denominator_output, cancel)?;
    let magnitude = natural_from_canonical_limbs(&numerator_output[..n], cancel)?;
    let denominator = natural_from_canonical_limbs(&denominator_output[..d], cancel)?;
    let numerator = integer_from_parts(sign, magnitude, cancel)?;
    Ok(RationalRef { numerator, denominator })
}

fn load(words: &[u32]) -> u128 {
    let mut value = 0_u128;
    for &word in words.iter().rev() {
        value = (value << u32::BITS) | u128::from(word);
    }
    value
}

fn signed_add(ls: IntegerSign, a: u128, rs: IntegerSign, b: u128) -> (IntegerSign, u128) {
    use IntegerSign::{Negative, Positive, Zero};
    match (ls, rs) {
        (Zero, _) => (rs, b),
        (_, Zero) => (ls, a),
        (Positive, Positive) | (Negative, Negative) => (ls, a + b),
        _ => match a.cmp(&b) {
            Ordering::Greater => (ls, a - b),
            Ordering::Equal => (Zero, 0),
            Ordering::Less => (rs, b - a),
        },
    }
}

fn product_sign(a: IntegerSign, b: IntegerSign) -> IntegerSign {
    use IntegerSign::{Negative, Positive, Zero};
    match (a, b) {
        (Zero, _) | (_, Zero) => Zero,
        (Positive, Positive) | (Negative, Negative) => Positive,
        _ => Negative,
    }
}

fn gcd(mut a: u128, mut b: u128, cancel: CancellationToken<'_>) -> Result<u128> {
    // 每轮保持 gcd(a,b)，余数严格小于除数。双方适合 u64 时余下各轮都不增宽。
    while b > 1 && (a | b) > u128::from(u64::MAX) {
        observe(cancel)?;
        (a, b) = (b, a % b);
    }
    if b <= 1 { return Ok(if b == 0 { a } else { 1 }); }
    let (mut a, mut b) = (a as u64, b as u64);
    while b > 1 {
        observe(cancel)?;
        (a, b) = (b, a % b);
    }
    Ok(u128::from(if b == 0 { a } else { 1 }))
}
