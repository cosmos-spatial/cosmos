use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_memory::BufferLayout;
use cosmos_numeric::{
    NaturalCapacity, QuadraticComparisonCapacity, RationalSeparatorCapacity,
    quadratic_comparison_capacity, rational_separator_capacity,
};

use crate::{PrimitiveFragment, QualifiedFragment, overlap_preflight::{bits, endpoint_fits}};

/// 严格内点与禁点避让的独占暂存和输出幅值计划。
/// 布局不包括输入、控制对象及存储所有者，不能单独作为预算准入。
pub struct InteriorPointCapacity {
    pub(super) input_bits: u64,
    pub(super) projection: QuadraticComparisonCapacity,
    pub(super) recovery: QuadraticComparisonCapacity,
    pub(super) separator: RationalSeparatorCapacity,
    pub(super) extreme_words: usize,
    pub(super) output_words: usize,
    workspace_layout: BufferLayout<u32>,
    output_layout: BufferLayout<u32>,
}

impl InteriorPointCapacity {
    pub fn workspace_layout(&self) -> BufferLayout<u32> { self.workspace_layout }
    pub fn output_layout(&self) -> BufferLayout<u32> { self.output_layout }

    /// 原片的几何资格已成立。旧许可超出时，重新核实际分量是否落入本次计划。
    pub(super) fn check_fragment(&self, fragment: QualifiedFragment<'_, '_, '_>) -> Result<()> {
        let limit = self.input_bits;
        if fragment.allows([limit; 2]) { return Ok(()); }
        let (coefficients, endpoints) = match fragment.fragment() {
            PrimitiveFragment::Segment { line, endpoints } => ([line.a, line.b, line.c], endpoints),
            PrimitiveFragment::Arc { circle, endpoints, .. } => ([circle.h, circle.k, circle.radius_squared], endpoints),
        };
        if coefficients.into_iter().any(|value| bits(value) > limit)
            || endpoints.into_iter().any(|point| !endpoint_fits(point, limit))
        {
            return Err(overflow());
        }
        Ok(())
    }
}

/// 规划许可 `L >= 1`，覆盖原片和全部禁点的规范有理分量。
/// `precision=None` 提供定理 X 完整搜索，`Some(p)` 明确限制二进精度。
/// 完整计划提供有理投影分隔和恢复所需的最大幅值，不初始化工作区。
/// 时间和控制空间 O(1)，位数、字数、预算布局溢出原样返回表示容量错误。
pub fn interior_point_capacity(input_bits: u64, precision: Option<u64>) -> Result<InteriorPointCapacity> {
    // 有理极值 h±√rho 的算术许可至多 2L+1，两项非平方分量仍各至多 L。
    let projected = input_bits.checked_mul(2).and_then(|v| v.checked_add(1)).ok_or_else(overflow)?;
    if input_bits == 0 { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let extreme_words = NaturalCapacity::for_max_bits(projected)?.limb_capacity();
    let projection = quadratic_comparison_capacity(projected)?;
    let separator = rational_separator_capacity(projected, precision)?;
    let q = separator.output_capacity().max_bits();
    // 线恢复至多 q+3L+3；圆根内数依 q−h、平方、相减求值，至多 2q+3L+4。
    // 有理根折叠和规范中心复制共享同一输出上界，额外留两个复制许可位。
    let output_bits = q.checked_mul(2).and_then(|v| input_bits.checked_mul(3).and_then(|h| v.checked_add(h)))
        .and_then(|v| v.checked_add(6)).ok_or_else(overflow)?;
    let recovery = quadratic_comparison_capacity(output_bits)?;
    let output_words = NaturalCapacity::for_max_bits(output_bits)?.limb_capacity();
    let workspace = [projection.amplitude_layout().capacity(), separator.workspace_layout().capacity(), recovery.amplitude_layout().capacity()]
        .into_iter().max().ok_or_else(overflow)?;
    let workspace_words = extreme_words.checked_mul(8).and_then(|v| v.checked_add(workspace)).ok_or_else(overflow)?;
    let output_total = output_words.checked_mul(8).ok_or_else(overflow)?;
    Ok(InteriorPointCapacity {
        input_bits, projection, recovery, separator, extreme_words, output_words,
        workspace_layout: layout(workspace_words)?, output_layout: layout(output_total)?,
    })
}

fn layout(words: usize) -> Result<BufferLayout<u32>> {
    BufferLayout::for_capacity(u64::try_from(words).map_err(|_| overflow())?)
}

pub(super) fn overflow() -> Error { Error::new(ErrorCode::RepresentationCapacityExceeded) }
