//! 定理 X 的严格有理分隔，工作区按实际尝试使用前缀。

mod capacity;
mod dyadic;

pub use capacity::{RationalSeparatorCapacity, rational_separator_capacity};

use core::cmp::Ordering;

use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

use crate::{
    IntegerSign, QuadraticRef, QuadraticWorkspace, RationalRef, RationalSlot, RationalWorkspace,
    add_natural, add_rational, common::observe, compare_bound_radical, natural_add_capacity,
    natural_from_canonical_limbs, quadratic_comparison_capacity, rational_arithmetic_capacity,
    rational_operation_capacity::component_bits, rational_sum::signed_sum,
};

use capacity::StepLayout;
use dyadic::{dyadic_offset, normalize_parts};

/// 为严格有序的合法二次标量构造 `left < q < right` 的规范有理数。
/// 不严格有序返回 `ContractMismatch`；不足的显式精度界返回表示容量错误。
/// 先取消，再核实际分量位宽、两个输出片和完整暂存，预检失败前不写幅值。
/// 允许不同二次域。有理对走正分母中介分数，混合情况先试严格可用的中心。
/// 根式仅对下端构造格距 2^-p 的严格上界，逐倍增 p 至多达到定理 X 的 D(H)。
/// 此时上界比下端至多多 2^-D，小于两个输入的真实间隔。
/// 输入、独占暂存不影响返回寿命。H 是最大输入位长，时间 O(H³ log(H+1))，
/// 幅值暂存 O(H) 位。只处理各阶段有效前缀，无分配、浮点或共享可写状态。
pub fn strict_rational_separator<'o>(
    left: &QuadraticRef<'_, '_, '_>, right: &QuadraticRef<'_, '_, '_>,
    output: RationalSlot<'o>, workspace: &mut [u32], capacity: &RationalSeparatorCapacity,
    cancel: CancellationToken<'_>,
) -> Result<RationalRef<'o, 'o>> {
    observe(cancel)?;
    let h = bits(left).max(bits(right));
    let output_words = capacity.output_capacity().limb_capacity();
    if h > capacity.input_bits || workspace.len() < capacity.workspace_layout().capacity()
        || output.numerator.len() < output_words || output.denominator.len() < output_words
    {
        return Err(capacity::overflow());
    }
    let compare = quadratic_comparison_capacity(h)?;
    if order(left, right, workspace, &compare, cancel)? != Ordering::Less {
        return Err(Error::new(ErrorCode::ContractMismatch));
    }
    // 单个根号的符号已经保证中心在相应端点的严格内侧。
    let lc = QuadraticRef::rational(left.center());
    let rc = QuadraticRef::rational(right.center());
    let center = if matches!(left.sign(), IntegerSign::Negative)
        && order(&lc, right, workspace, &compare, cancel)? == Ordering::Less
    {
        Some(left.center())
    } else if matches!(right.sign(), IntegerSign::Positive)
        && order(left, &rc, workspace, &compare, cancel)? == Ordering::Less
    {
        Some(right.center())
    } else {
        None
    };
    if left.radicand().is_none() && right.radicand().is_none() {
        return mediant(left.center(), right.center(), output, workspace, &StepLayout::new(h, 0)?, cancel);
    }
    if let Some(center) = center {
        let mut slots = QuadraticWorkspace::from_buffer(workspace, &compare)?;
        return copy_value(center, output, &mut slots.arithmetic, cancel);
    }

    let mut p = 0;
    loop {
        let step = StepLayout::new(h, p)?;
        let (natural, rest) = workspace.split_at_mut(step.natural_words * 6);
        let w = step.output.limb_capacity();
        let (values, rest) = rest.split_at_mut(w * 4);
        let (offset, candidate) = values.split_at_mut(w * 2);
        let (on, od) = offset.split_at_mut(w);
        let (cn, cd) = candidate.split_at_mut(w);
        let mut pieces = natural.chunks_exact_mut(step.natural_words);
        let values = core::array::from_fn(|_| pieces.next().expect("自然数分区已预检"));
        let mut work = QuadraticWorkspace::from_buffer(rest, &step.compare)?.arithmetic;
        let offset = dyadic_offset(left.radicand(), left.sign(), p, values,
            RationalSlot { numerator: on, denominator: od }, &mut work, cancel)?;
        let arithmetic = rational_arithmetic_capacity(left.center(), &offset)?;
        let candidate = add_rational(left.center(), &offset, cn, cd, work, &arithmetic, cancel)?;
        let q = QuadraticRef::rational(&candidate);
        let compare = quadratic_comparison_capacity(h.max(component_bits(&candidate)))?;
        if order(&q, right, rest, &compare, cancel)? == Ordering::Less {
            let mut work = QuadraticWorkspace::from_buffer(rest, &compare)?.arithmetic;
            return copy_value(&candidate, output, &mut work, cancel);
        }
        if p == capacity.limit {
            return Err(if capacity.complete { Error::new(ErrorCode::InternalInvariantViolation) } else { capacity::overflow() });
        }
        p = p.saturating_mul(2).max(1).min(capacity.limit);
    }
}

fn order(left: &QuadraticRef<'_, '_, '_>, right: &QuadraticRef<'_, '_, '_>, workspace: &mut [u32],
    capacity: &crate::QuadraticComparisonCapacity, cancel: CancellationToken<'_>) -> Result<Ordering> {
    compare_bound_radical(left.into(), right.into(), QuadraticWorkspace::from_buffer(workspace, capacity)?, capacity, cancel)
}

fn bits(value: &QuadraticRef<'_, '_, '_>) -> u64 {
    component_bits(value.center()).max(value.radicand().map_or(1, component_bits))
}

fn copy_value<'o>(value: &RationalRef<'_, '_>, output: RationalSlot<'o>, work: &mut RationalWorkspace<'_>,
    cancel: CancellationToken<'_>) -> Result<RationalRef<'o, 'o>> {
    let n = natural_from_canonical_limbs(value.numerator().magnitude().limbs(), cancel)?;
    let d = natural_from_canonical_limbs(value.denominator().limbs(), cancel)?;
    normalize_parts(n, d, value.numerator().sign(), output, work, cancel)
}

fn mediant<'o>(a: &RationalRef<'_, '_>, b: &RationalRef<'_, '_>, output: RationalSlot<'o>,
    workspace: &mut [u32], step: &StepLayout, cancel: CancellationToken<'_>) -> Result<RationalRef<'o, 'o>> {
    let w = step.output.limb_capacity();
    let (num, rest) = workspace.split_at_mut(w);
    let (den, rest) = rest.split_at_mut(w);
    let an = a.numerator();
    let bn = b.numerator();
    let (sign, n) = signed_sum(an.magnitude(), an.sign(), bn.magnitude(), bn.sign(), num, cancel)?;
    let dc = natural_add_capacity(a.denominator(), b.denominator())?;
    let d = add_natural(a.denominator(), b.denominator(), den, &dc, cancel)?;
    let mut work = QuadraticWorkspace::from_buffer(rest, &step.compare)?.arithmetic;
    // 两个正分母为严格正的权，故中介分数严格介于两有理输入之间。
    normalize_parts(n, d, sign, output, &mut work, cancel)
}
