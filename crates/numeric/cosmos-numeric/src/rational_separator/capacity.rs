use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_memory::BufferLayout;

use crate::{NaturalCapacity, QuadraticComparisonCapacity, quadratic_comparison_capacity};

/// 严格有理分隔的最大精度、两个独占输出槽与一个独占暂存布局。
/// 规划不申请或初始化任何幅值，完整调用须另计活跃输入与控制对象。
pub struct RationalSeparatorCapacity {
    pub(super) input_bits: u64,
    pub(super) limit: u64,
    pub(super) complete: bool,
    pub(super) terminal: StepLayout,
}

impl RationalSeparatorCapacity {
    /// 每个独占输出槽的初始化容量。成功值只借写后规范有效前缀。
    pub fn output_capacity(&self) -> &NaturalCapacity { &self.terminal.output }
    /// 暂存布局，内容在成功后可立即覆写或归还。
    pub fn workspace_layout(&self) -> BufferLayout<u32> { self.terminal.layout }
}

/// 规划位宽 `H >= 1`。`None` 使用定理 X 的完整上界 `120(2H+2)+3`，
/// `Some(p)` 可显式限制搜索精度。有限计划可能因间隔过窄返回表示容量不足。
/// 有理输入对总可用 `Some(0)`，该计划也覆盖粗根界及中心探测。
/// O(1) 时间、无分配，位数、字数与字节换算均受检。
pub fn rational_separator_capacity(input_bits: u64, precision: Option<u64>) -> Result<RationalSeparatorCapacity> {
    if input_bits == 0 { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let bound = input_bits.checked_mul(240).and_then(|h| h.checked_add(243)).ok_or_else(overflow)?;
    let limit = precision.unwrap_or(bound).min(bound);
    Ok(RationalSeparatorCapacity { input_bits, limit, complete: limit == bound, terminal: StepLayout::new(input_bits, limit)? })
}

pub(super) struct StepLayout {
    pub(super) natural_words: usize,
    pub(super) output: NaturalCapacity,
    pub(super) compare: QuadraticComparisonCapacity,
    pub(super) layout: BufferLayout<u32>,
}

impl StepLayout {
    pub(super) fn new(h: u64, p: u64) -> Result<Self> {
        // 自然暂存覆盖 H+2p 位的移位值以及除法、平方根和加一的保守容量。
        let natural_bits = p.checked_mul(2).and_then(|v| v.checked_add(h)).and_then(|v| v.checked_add(3)).ok_or_else(overflow)?;
        let natural = NaturalCapacity::for_max_bits(natural_bits)?;
        // 二进分数最多 H+p+2 位，和的有理运算位许可至多 2H+p+3。
        let output_bits = h.checked_mul(2).and_then(|v| v.checked_add(p)).and_then(|v| v.checked_add(3)).ok_or_else(overflow)?;
        let output = NaturalCapacity::for_max_bits(output_bits)?;
        let compare = quadratic_comparison_capacity(output_bits)?;
        let natural_words = natural.limb_capacity();
        let words = natural_words.checked_mul(6)
            .and_then(|v| output.limb_capacity().checked_mul(4).and_then(|w| v.checked_add(w)))
            .and_then(|v| v.checked_add(compare.amplitude_layout().capacity())).ok_or_else(overflow)?;
        let layout = BufferLayout::for_capacity(u64::try_from(words).map_err(|_| overflow())?)?;
        Ok(Self { natural_words, output, compare, layout })
    }
}

pub(super) fn overflow() -> Error { Error::new(ErrorCode::RepresentationCapacityExceeded) }
