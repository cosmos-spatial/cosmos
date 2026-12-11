//! 片段资格、载体构造和区间比较串行共用的幅值规划。
use crate::{LineCircleCapacity, line_circle_capacity};
use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_memory::BufferLayout;
use cosmos_numeric::{QuadraticComparisonCapacity, quadratic_comparison_capacity};

/// H 为载体分量上限，E 独立覆盖四端点的中心和根内数。
/// F=58H+36，L=max(E,F)，比较槽 M=17L+15、算术槽 W=2M+3。
/// 仅描述幅值，不拥有存储或签发整调用预算准入。
pub struct SegmentArcCapacity {
    pub(crate) carrier: LineCircleCapacity,
    pub(crate) comparison: QuadraticComparisonCapacity,
    endpoint_bits: u64,
    workspace: BufferLayout<u32>,
}

impl SegmentArcCapacity {
    /// 端点每个规范有理分量的 E 位前件；O(1)，只读。
    pub fn endpoint_max_bits(&self) -> u64 {
        self.endpoint_bits
    }
    /// 读取原载体构造容量，含 H/F 和独立输出布局；O(1)，只读。
    pub fn carrier_capacity(&self) -> &LineCircleCapacity {
        &self.carrier
    }
    /// 读取资格与比较阶段的九有理槽、八算术槽规划；O(1)，只读。
    pub fn comparison_capacity(&self) -> &QuadraticComparisonCapacity {
        &self.comparison
    }
    /// 各串行阶段所需字数的最大值；已初始化、独占且与输入和输出分离。
    pub fn workspace_layout(&self) -> BufferLayout<u32> {
        self.workspace
    }
    /// 沿用载体的两点输出，不在筛选时另建第二份输出存储。
    pub fn output_layout(&self) -> BufferLayout<u32> {
        self.carrier.output_layout()
    }
}

/// 受检规划一次闭线段/闭圆弧求交，H/E≥1；零为内部前件错误。
/// 工作区取载体布局与比较布局的最大值，资格阶段不超过比较布局。
/// 位数、字数和字节换算溢出保留 RepresentationCapacityExceeded；O(1)，无分配。
/// 输入、所有描述和对齐等控制数据另计，不承诺完整机器栈或外层硬预算。
pub fn segment_arc_capacity(
    carrier_max_bits: u64,
    endpoint_max_bits: u64,
) -> Result<SegmentArcCapacity> {
    if endpoint_max_bits == 0 {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let carrier = line_circle_capacity(carrier_max_bits)?;
    let comparison = quadratic_comparison_capacity(
        endpoint_max_bits.max(carrier.component_capacity().max_bits()),
    )?;
    let words = carrier
        .workspace_layout()
        .capacity()
        .max(comparison.amplitude_layout().capacity());
    let words =
        u64::try_from(words).map_err(|_| Error::new(ErrorCode::RepresentationCapacityExceeded))?;
    Ok(SegmentArcCapacity {
        carrier,
        comparison,
        endpoint_bits: endpoint_max_bits,
        workspace: BufferLayout::for_capacity(words)?,
    })
}
