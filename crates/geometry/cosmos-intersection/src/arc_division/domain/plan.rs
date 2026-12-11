//! 显式弧域判定布局。仅报价字区和排序索引，不创建资源所有权。

use super::{
    super::{arc, short},
    orbit, rational_turn,
    source_product::exponents,
};
use crate::{QualifiedFragment, overlap_preflight::observe};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::{
    FieldStorage, IntegerSign, QuadraticComparisonCapacity, RationalRef, compare_natural,
};
use cosmos_polynomial::{Polynomial, Workspace, low_degree_words};
use core::cmp::Ordering;

/// 实际值逐步受检。各字宽是调用方准入选择，不是全局精度上限。
pub struct ArcDomainPlan<'a> {
    pub field_width: usize,
    pub coefficient_width: usize,
    pub polynomial_width: usize,
    pub polynomial_work_width: usize,
    pub prime_limit: u32,
    pub comparison: &'a QuadraticComparisonCapacity,
}

/// 全部切片已初始化并独占。系数、低次证据和有序索引的生命期由调用内部约束。
pub struct ArcDomainWorkspace<'a> {
    pub fields: &'a mut [u32],
    pub comparison: &'a mut [u32],
    pub coefficients: &'a mut [u32],
    pub low_degree: &'a mut [u32],
    pub order: &'a mut [usize],
    pub turns: [&'a mut [u32]; 2],
}

/// 每个独占输入区的长度。除 order 是 usize 数，其余均以 u32 字计。
/// 外层同时计入控制对象、幅值及输出的实际容量。
pub struct ArcDomainLayout {
    pub fields: usize,
    pub comparison: usize,
    pub coefficients: usize,
    pub low_degree: usize,
    pub order: usize,
    pub turns: [usize; 2],
}

/// 按已有规范比例给出不带猜测时的存储长度，所有乘加受检。
/// O(1) 控制与字区规划，不查询预算或写内存。实际算术仍检查所选的每个槽宽。
pub fn arc_domain_layout(
    ratio: &RationalRef<'_, '_>,
    plan: &ArcDomainPlan<'_>,
    cancel: CancellationToken<'_>,
) -> Result<ArcDomainLayout> {
    let kind = position(ratio, cancel)?;
    let mut result = empty_layout();
    if kind == Position::Start || kind == Position::End {
        return Ok(result);
    }
    result.comparison = plan.comparison.amplitude_layout().capacity();
    let width = plan.field_width;
    if kind == Position::Half {
        result.fields = fields::<93>(width)?
            .checked_add(fields::<96>(width)?)
            .ok_or_else(short)?;
        return Ok(result);
    }
    general_layout(ratio, plan, exponents(ratio, cancel)?.coefficients)
}

/// 来源探测需要的初始化字数。端点和半分保留原报价，不读取这段暂存。
pub fn arc_domain_probe_words(plan: &ArcDomainPlan<'_>) -> Result<usize> {
    fields::<4>(plan.field_width)
}

/// 按真实已检源规划无试点的单弧域判定。正分母无须先转换为机器索引。
/// 定向等式及共同域由调用方探测暂存精确核对，探测区可在本调用结束后回收。
/// 快路与一般路径均包含随后执行时的来源再核对。可使用旧的保守报价供带试点调用。
pub fn arc_domain_layout_for_source(
    source: QualifiedFragment<'_, '_, '_>,
    ratio: &RationalRef<'_, '_>,
    plan: &ArcDomainPlan<'_>,
    probe: &mut [u32],
    cancel: CancellationToken<'_>,
) -> Result<ArcDomainLayout> {
    observe(cancel)?;
    let input = arc(source)?;
    if position(ratio, cancel)? != Position::General {
        return arc_domain_layout(ratio, plan, cancel);
    }
    let width = plan.field_width;
    let mut probe = FieldStorage::from_buffer(probe, [width; 4], width)?;
    if let Some(h) = rational_turn::classify(&input, &mut probe, cancel)? {
        let mut layout = empty_layout();
        layout.fields = arc_domain_probe_words(plan)?;
        if rational_turn::admitted(h, ratio) {
            layout.comparison = plan.comparison.amplitude_layout().capacity();
            layout.fields = layout.fields.max(rational_turn::words(width)?);
            layout.turns = [1; 2];
        }
        return Ok(layout);
    }
    let multiplier = orbit::multiplier(&input, &mut probe, cancel)?;
    general_layout(
        ratio,
        plan,
        orbit::coefficient_count(exponents(ratio, cancel)?.b, multiplier)?,
    )
}

fn empty_layout() -> ArcDomainLayout {
    ArcDomainLayout {
        fields: 0,
        comparison: 0,
        coefficients: 0,
        low_degree: 0,
        order: 0,
        turns: [0; 2],
    }
}

fn general_layout(
    ratio: &RationalRef<'_, '_>,
    plan: &ArcDomainPlan<'_>,
    n: usize,
) -> Result<ArcDomainLayout> {
    let mut result = empty_layout();
    result.comparison = plan.comparison.amplitude_layout().capacity();
    let width = plan.field_width;
    let ratio_work = fields::<144>(width)?;
    result.fields = fields::<141>(width)?.max(
        fields::<6>(width)?
            .checked_mul(2)
            .and_then(|n| n.checked_add(ratio_work))
            .ok_or_else(short)?,
    );
    result.coefficients = Polynomial::words(n, plan.coefficient_width)?;
    let proof = low_degree_words(n, plan.polynomial_width)?;
    let polynomial_work = Workspace::words(plan.polynomial_work_width)?;
    result.low_degree = proof
        .checked_mul(3)
        .and_then(|n| n.checked_add(polynomial_work))
        .ok_or_else(short)?;
    result.order = n - 1;
    result.turns = [
        ratio.denominator().limbs().len(),
        ratio.numerator().magnitude().limbs().len(),
    ];
    Ok(result)
}

#[derive(PartialEq, Eq)]
pub(super) enum Position {
    Start,
    End,
    Half,
    General,
}

pub(super) fn position(
    ratio: &RationalRef<'_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<Position> {
    observe(cancel)?;
    let a = ratio.numerator();
    let b = ratio.denominator();
    if matches!(a.sign(), IntegerSign::Negative) {
        return Err(Error::new(ErrorCode::ContractMismatch));
    }
    if matches!(a.sign(), IntegerSign::Zero) {
        return Ok(Position::Start);
    }
    match compare_natural(a.magnitude(), b, cancel)? {
        Ordering::Greater => Err(Error::new(ErrorCode::ContractMismatch)),
        Ordering::Equal => Ok(Position::End),
        Ordering::Less if a.magnitude().limbs() == [1] && b.limbs() == [2] => Ok(Position::Half),
        Ordering::Less => Ok(Position::General),
    }
}

pub(super) fn fields<const N: usize>(width: usize) -> Result<usize> {
    FieldStorage::<N>::words([width; N], width)
}

pub(super) fn take<'a, T>(rest: &mut &'a mut [T], n: usize) -> Result<&'a mut [T]> {
    let (head, tail) = core::mem::take(rest)
        .split_at_mut_checked(n)
        .ok_or_else(short)?;
    *rest = tail;
    Ok(head)
}
