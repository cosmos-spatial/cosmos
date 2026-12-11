//! 设计 §2、§4 的 H/F/W 和两份独立初始化缓冲布局。
use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_memory::BufferLayout;
use cosmos_numeric::NaturalCapacity;

/// H 覆盖六个规范有理输入的全部分量；构造槽 F=58H+36、工作槽 W=2F+3。
/// 只描述幅值区，不取得存储、计账或签发整调用准入。
pub struct LineCircleCapacity {
    input_bits: u64,
    component: NaturalCapacity,
    arithmetic: NaturalCapacity,
    workspace: BufferLayout<u32>,
    output: BufferLayout<u32>,
}

impl LineCircleCapacity {
    /// 输入数学位上限 H；O(1)，无共享写或存储转移。
    pub fn input_max_bits(&self) -> u64 {
        self.input_bits
    }
    /// 每个构造/输出幅值区的 F 位完整容量；不放宽逐步原语许可。
    pub fn component_capacity(&self) -> &NaturalCapacity {
        &self.component
    }
    /// R0～R7 的 W 位完整容量。
    pub fn arithmetic_capacity(&self) -> &NaturalCapacity {
        &self.arithmetic
    }
    /// 26ℓ(F)+8ℓ(W) 个 u32；调用前完整初始化并独占。
    pub fn workspace_layout(&self) -> BufferLayout<u32> {
        self.workspace
    }
    /// 两点八有理槽共 16ℓ(F) 个 u32；与输入及工作区分离。
    pub fn output_layout(&self) -> BufferLayout<u32> {
        self.output
    }
}

/// 受检规划借用载体求交的两份独立存储；H≥1，零为库内前件错误。
/// 位数乘加、字数累计、usize/字节布局溢出沿 RepresentationCapacityExceeded。
/// O(1) 时间/空间，无输入扫描、分配、取消或共享可写状态。
/// 输入借用、控制描述、固定常量、对齐和调用栈另计，布局不代表预算准入。
pub fn line_circle_capacity(input_max_bits: u64) -> Result<LineCircleCapacity> {
    if input_max_bits == 0 {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let overflow = || Error::new(ErrorCode::RepresentationCapacityExceeded);
    let f = line_circle_component_bits(input_max_bits)?;
    let w = f.checked_mul(2).and_then(|n| n.checked_add(3)).ok_or_else(overflow)?;
    let component = NaturalCapacity::for_max_bits(f)?;
    let arithmetic = NaturalCapacity::for_max_bits(w)?;
    let c = u64::try_from(component.limb_capacity()).map_err(|_| overflow())?;
    let r = u64::try_from(arithmetic.limb_capacity()).map_err(|_| overflow())?;
    let work = c
        .checked_mul(26)
        .and_then(|g| r.checked_mul(8).and_then(|r| g.checked_add(r)))
        .ok_or_else(overflow)?;
    let out = c.checked_mul(16).ok_or_else(overflow)?;
    Ok(LineCircleCapacity {
        input_bits: input_max_bits,
        component,
        arithmetic,
        workspace: BufferLayout::for_capacity(work)?,
        output: BufferLayout::for_capacity(out)?,
    })
}

/// 线圆构造分量的受检标量许可，可独立用于下游支撑规划。
pub(crate) fn line_circle_component_bits(h: u64) -> Result<u64> {
    h.checked_mul(58)
        .and_then(|value| value.checked_add(36))
        .ok_or_else(|| Error::new(ErrorCode::RepresentationCapacityExceeded))
}
