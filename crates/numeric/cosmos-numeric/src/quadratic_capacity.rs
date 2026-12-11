//! 规范 01 §4.17 定理 J 的九有理槽与八自然数槽容量。
use crate::{NaturalCapacity, RationalOperationCapacity,
    rational_operation_capacity::operation_capacity_for_bits};
use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_memory::BufferLayout;

/// L 为输入各规范有理分量位数上限；九有理槽各两片 M=17L+15 位，
/// 八自然数槽各 W=2M+3 位。仅规划已初始化存储的需求，不拥有或申请。
/// 完整受控工作集还须计入借用输入、此描述、槽描述、对齐与调用控制数据。
pub struct QuadraticComparisonCapacity {
    input_bits: u64,
    pub(crate) operation: RationalOperationCapacity,
    amplitude: BufferLayout<u32>,
}

impl QuadraticComparisonCapacity {
    /// 读取输入数学位前件 L；O(1)，无分配或共享写。
    pub fn input_max_bits(&self) -> u64 { self.input_bits }
    /// C0～C8 每个分子、分母幅值区的 M 位许可及完整字布局。
    pub fn comparison_capacity(&self) -> &NaturalCapacity { self.operation.result_capacity() }
    /// R0～R7 各自 W 位许可及完整字布局；不扩大步骤的数学位范围。
    pub fn workspace_capacity(&self) -> &NaturalCapacity { self.operation.workspace_capacity() }
    /// 18 个比较幅值区与 8 个工作幅值区的合计布局；不含控制描述和输入。
    /// 调用方可依每片容量拆分一个已初始化独占缓冲，或采用相同大小的分离存储。
    pub fn amplitude_layout(&self) -> BufferLayout<u32> { self.amplitude }
}

/// 为多次串行比较规划相同布局；L≥1，所有乘加、字数取整及布局换算受检。
/// 无输入扫描、分配、取消或共享写，O(1)；L=0 为前件错误，溢出为容量错误。
/// 18 个 M 位幅值区和 8 个 W 位幅值区均须由调用方初始化且相互独占。
/// 每次执行检查真实分量≤L及全部片长；四则原语继续逐步核真实操作数位许可。
pub fn quadratic_comparison_capacity(input_max_bits: u64) -> Result<QuadraticComparisonCapacity> {
    if input_max_bits == 0 { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let result = input_max_bits.checked_mul(17).and_then(|n| n.checked_add(15))
        .ok_or_else(|| Error::new(ErrorCode::RepresentationCapacityExceeded))?;
    let workspace = result.checked_mul(2).and_then(|n| n.checked_add(3))
        .ok_or_else(|| Error::new(ErrorCode::RepresentationCapacityExceeded))?;
    let operation = operation_capacity_for_bits(result, workspace)?;
    let c = u64::try_from(operation.result_capacity().limb_capacity())
        .map_err(|_| Error::new(ErrorCode::RepresentationCapacityExceeded))?;
    let r = u64::try_from(operation.workspace_capacity().limb_capacity())
        .map_err(|_| Error::new(ErrorCode::RepresentationCapacityExceeded))?;
    let words = c.checked_mul(18).and_then(|n| r.checked_mul(8).and_then(|w| n.checked_add(w)))
        .ok_or_else(|| Error::new(ErrorCode::RepresentationCapacityExceeded))?;
    let amplitude = BufferLayout::for_capacity(words)?;
    Ok(QuadraticComparisonCapacity { input_bits: input_max_bits, operation, amplitude })
}
