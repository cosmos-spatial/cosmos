use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_memory::BufferLayout;
use cosmos_numeric::{NaturalCapacity, QuadraticComparisonCapacity, quadratic_comparison_capacity};

/// 制造格查询的独占初始化字布局。控制对象、活输入和所有者须另计。
pub struct GridLocationCapacity {
    pub(super) input_bits: u64,
    pub(super) relative_words: usize,
    pub(super) compare: QuadraticComparisonCapacity,
    layout: BufferLayout<u32>,
}

impl GridLocationCapacity {
    pub fn workspace_layout(&self) -> BufferLayout<u32> { self.layout }
}

/// L 覆盖查询的规范有理分量、格距与原点。规划 O(1)，无分配。
/// 两个变换分量需要 3L+2 位，索引和半格的二进有理数至多 64 位。
/// 字及字节换算受检，L=0 返回合同错误。
pub fn grid_location_capacity(input_bits: u64) -> Result<GridLocationCapacity> {
    if input_bits == 0 { return Err(Error::new(ErrorCode::ContractMismatch)); }
    // 先减原点再除格距，根内数除以格距平方。两种表达式均不超过 3L+2 位。
    let relative_bits = input_bits.checked_mul(3).and_then(|l| l.checked_add(2)).ok_or_else(overflow)?;
    let relative_words = NaturalCapacity::for_max_bits(relative_bits)?.limb_capacity();
    let compare = quadratic_comparison_capacity(relative_bits.max(64))?;
    let words = relative_words.checked_mul(4).and_then(|v| v.checked_add(compare.amplitude_layout().capacity())).ok_or_else(overflow)?;
    let layout = BufferLayout::for_capacity(u64::try_from(words).map_err(|_| overflow())?)?;
    Ok(GridLocationCapacity { input_bits, relative_words, compare, layout })
}

pub(super) fn overflow() -> Error { Error::new(ErrorCode::RepresentationCapacityExceeded) }
