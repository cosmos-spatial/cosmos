//! 互素、首项为正的整数直线三元组，暂存仅限单次比较。

use crate::storage::{capacity_error, invariant_error};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::RationalLineInput;
use cosmos_numeric::{
    IntegerRef, IntegerSign, NaturalCapacity, NaturalRef, RationalRef, compare_integer,
    div_rem_natural, gcd_natural, integer_from_parts, mul_natural,
};
use core::cmp::Ordering;

const SLOT_COUNT: usize = 14;

/// 规范直线整数三元组比较的单次工作区许可。
pub struct LineOrderCapacity {
    value: NaturalCapacity,
    scratch: NaturalCapacity,
    words: usize,
}

impl LineOrderCapacity {
    /// H 覆盖两侧所有有理系数的分子、分母位长。清分母的三因子积最多 3H 位，
    /// gcd 内部及除余至多 3H+1 位。各槽按较大的工作许可取整，算术保持各自位界。
    pub fn new(bits: u64) -> Result<Self> {
        let value_bits = bits.checked_mul(3).ok_or_else(capacity_error)?;
        let scratch_bits = value_bits.checked_add(1).ok_or_else(capacity_error)?;
        let value = NaturalCapacity::for_max_bits(value_bits)?;
        let scratch = NaturalCapacity::for_max_bits(scratch_bits)?;
        let words = scratch.limb_capacity().checked_mul(SLOT_COUNT).ok_or_else(capacity_error)?;
        Ok(Self { value, scratch, words })
    }

    pub fn workspace_words(&self) -> usize {
        self.words
    }

    /// @brief 比较已核有理直线清分母、去公因子、首非零项为正后的整数三元组。
    /// @pre 两直线的实际规范有理分量由本许可覆盖，法向非零。
    /// @complexity H 为分量位数，O(H³) 时间与 O(H) 位独占工作区。
    pub fn compare(
        &self, left: RationalLineInput<'_, '_, '_>, right: RationalLineInput<'_, '_, '_>,
        workspace: &mut [u32], cancel: CancellationToken<'_>,
    ) -> Result<Ordering> {
        compare(left, right, workspace, self, cancel)
    }
}

struct NormalizationScratch<'w> {
    cleared: [&'w mut [u32]; 3],
    gcd_pair: &'w mut [u32],
    gcd_all: &'w mut [u32],
    euclid: [&'w mut [u32]; 3],
}

/// @brief 依次比较两条已检有理直线的规范整数 A、B、C。
/// @pre 两线位于相同坐标系，法向量非零且使用两侧规划的独占暂存。
/// @complexity 固定次数的乘法、gcd 和除余，H 位输入在现有算法下最坏 O(H³) 时间、O(H) 位暂存。
/// @return 保持精确有符号顺序，任一算术错误或取消原传；返回值不借暂存。
pub(super) fn compare(
    left: RationalLineInput<'_, '_, '_>,
    right: RationalLineInput<'_, '_, '_>,
    workspace: &mut [u32],
    capacity: &LineOrderCapacity,
    cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    let workspace = workspace.get_mut(..capacity.workspace_words()).ok_or_else(capacity_error)?;
    let mut slots = workspace.chunks_exact_mut(capacity.scratch.limb_capacity());
    let mut take = || slots.next().ok_or_else(invariant_error);
    let left_output = [take()?, take()?, take()?];
    let right_output = [take()?, take()?, take()?];
    let mut scratch = NormalizationScratch {
        cleared: [take()?, take()?, take()?],
        gcd_pair: take()?,
        gcd_all: take()?,
        euclid: [take()?, take()?, take()?],
    };
    let left = normalize(left, left_output, &mut scratch, capacity, cancel)?;
    let right = normalize(right, right_output, &mut scratch, capacity, cancel)?;
    for (left, right) in left.iter().zip(&right) {
        let order = compare_integer(left, right, cancel)?;
        if order != Ordering::Equal {
            return Ok(order);
        }
    }
    Ok(Ordering::Equal)
}

/// 只让互斥的输出幅值跨两次归一化保留，清分母、gcd 和余数槽在同一批次内串行复用。
fn normalize<'o>(
    line: RationalLineInput<'_, '_, '_>,
    [out_a, out_b, out_c]: [&'o mut [u32]; 3],
    work: &mut NormalizationScratch<'_>,
    capacity: &LineOrderCapacity,
    cancel: CancellationToken<'_>,
) -> Result<[IntegerRef<'o>; 3]> {
    let [a, b, c] = [line.a, line.b, line.c];
    let first = match a.numerator().sign() {
        IntegerSign::Zero => b.numerator().sign(),
        sign => sign,
    };
    let flip = match first {
        IntegerSign::Negative => true,
        IntegerSign::Positive => false,
        IntegerSign::Zero => return Err(invariant_error()),
    };
    let [raw_a, raw_b, raw_c] = &mut work.cleared;
    let [x, y, remainder] = &mut work.euclid;
    let a_magnitude = clear_denominators(a, b, c, raw_a, x, &capacity.value, cancel)?;
    let b_magnitude = clear_denominators(b, a, c, raw_b, x, &capacity.value, cancel)?;
    let c_magnitude = clear_denominators(c, a, b, raw_c, x, &capacity.value, cancel)?;
    let gcd_ab = gcd_natural(
        &a_magnitude, &b_magnitude, work.gcd_pair, x, y, remainder,
        &capacity.value, &capacity.scratch, cancel,
    )?;
    let gcd = gcd_natural(
        &gcd_ab, &c_magnitude, work.gcd_all, x, y, remainder,
        &capacity.value, &capacity.scratch, cancel,
    )?;
    Ok([
        divide_coefficient(a.numerator().sign(), &a_magnitude, &gcd, flip, out_a, remainder, capacity, cancel)?,
        divide_coefficient(b.numerator().sign(), &b_magnitude, &gcd, flip, out_b, remainder, capacity, cancel)?,
        divide_coefficient(c.numerator().sign(), &c_magnitude, &gcd, flip, out_c, remainder, capacity, cancel)?,
    ])
}

/// 正分母积清去三项分母，U_i=|n_i|·d_j·d_k。先乘分母与该项幅值，保持两步分别在 2H、3H 内。
fn clear_denominators<'o>(
    value: &RationalRef<'_, '_>,
    other: &RationalRef<'_, '_>,
    last: &RationalRef<'_, '_>,
    output: &'o mut [u32],
    intermediate: &mut [u32],
    capacity: &NaturalCapacity,
    cancel: CancellationToken<'_>,
) -> Result<NaturalRef<'o>> {
    let pair = mul_natural(value.numerator().magnitude(), other.denominator(), intermediate, capacity, cancel)?;
    mul_natural(&pair, last.denominator(), output, capacity, cancel)
}

/// 归一化后每个非零系数只改变公因子及全局方向。余数须为零，零系数保持唯一的零符号。
fn divide_coefficient<'o>(
    sign: IntegerSign,
    magnitude: &NaturalRef<'_>,
    gcd: &NaturalRef<'_>,
    flip: bool,
    output: &'o mut [u32],
    remainder: &mut [u32],
    capacity: &LineOrderCapacity,
    cancel: CancellationToken<'_>,
) -> Result<IntegerRef<'o>> {
    let (value, rem) = div_rem_natural(magnitude, gcd, output, remainder, &capacity.value, &capacity.scratch, cancel)?;
    if !rem.limbs().is_empty() {
        return Err(invariant_error());
    }
    let sign = match (sign, flip) {
        (IntegerSign::Negative, true) => IntegerSign::Positive,
        (IntegerSign::Positive, true) => IntegerSign::Negative,
        _ => sign,
    };
    integer_from_parts(sign, value, cancel)
}
