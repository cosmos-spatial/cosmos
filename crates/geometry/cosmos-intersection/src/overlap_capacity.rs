//! 同载体重叠不构造新几何交点或坐标，只复用端点资格和比较幅值区。
use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_memory::BufferLayout;
use cosmos_numeric::{QuadraticComparisonCapacity, quadratic_comparison_capacity};

/// H 覆盖真实载体系数，E 覆盖端点中心/根内数；L=max(H,E)。
/// 九有理槽各 M=17L+15 位，八算术槽各 W=2M+3 位；不拥有存储。
pub struct SameCarrierOverlapCapacity {
    carrier_bits: u64,
    endpoint_bits: u64,
    pub(crate) comparison: QuadraticComparisonCapacity,
}

impl SameCarrierOverlapCapacity {
    /// 真实载体规范分量位数上限 H；O(1)，只读。
    pub fn carrier_max_bits(&self) -> u64 {
        self.carrier_bits
    }
    /// 四端点中心和根内数规范分量位数上限 E；O(1)，只读。
    pub fn endpoint_max_bits(&self) -> u64 {
        self.endpoint_bits
    }
    /// 九有理槽与八算术槽的原有比较规划；O(1)，只读。
    pub fn comparison_capacity(&self) -> &QuadraticComparisonCapacity {
        &self.comparison
    }
    /// 唯一已初始化独占幅值区；输入、控制描述、栈及对齐另计。
    pub fn workspace_layout(&self) -> BufferLayout<u32> {
        self.comparison.amplitude_layout()
    }
}

/// 规划两闭支撑求交的幅值区，H/E≥1；O(1)，无分配和共享写。
/// 零位前件为 InternalInvariantViolation，受检换算溢出保留容量错误。
/// 结果只借原始输入，无输出幅值区；不签发外层预算或部署机器栈保证。
pub fn same_carrier_overlap_capacity(h: u64, e: u64) -> Result<SameCarrierOverlapCapacity> {
    if h == 0 || e == 0 {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    Ok(SameCarrierOverlapCapacity {
        carrier_bits: h,
        endpoint_bits: e,
        comparison: quadratic_comparison_capacity(h.max(e))?,
    })
}
