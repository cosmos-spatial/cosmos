//! 借用式有理四则及准确有理根的统一槽布局容量。
use crate::{NaturalCapacity, RationalRef};
use cosmos_foundation::{Error, ErrorCode, Result, checked::{checked_add, checked_ceil_div}};

/// 两个输出幅值区及八个工作幅值区的容量；不拥有存储、不构成预算准入。
/// 调用方还须计量此描述、工作区描述、对齐和同时存活的输入/控制数据。
pub struct RationalOperationCapacity {
    result: NaturalCapacity,
    workspace: NaturalCapacity,
}

impl RationalOperationCapacity {
    /// Qn/Qd 各自的完整容量；O(1)，不取得存储或延长输入寿命。
    pub fn result_capacity(&self) -> &NaturalCapacity { &self.result }

    /// R0～R7 各自的完整容量；O(1)，不取得存储或扩大数学位许可。
    pub fn workspace_capacity(&self) -> &NaturalCapacity { &self.workspace }
}

pub(crate) fn component_bits(input: &RationalRef<'_, '_>) -> u64 {
    input.numerator().magnitude().bit_len().max(input.denominator().bit_len())
}

/// f/g 为左右规范分量的最大位数；直接积及带进位和至多 f+g+1 位。
/// gcd 的 K+1 位槽再留一位。零仍取 bit(0)=1；所有加法受检。
/// O(1)，不读取逐字内容、分配或保存借用；溢出返回表示容量错误。
pub(crate) fn arithmetic_bits(left: &RationalRef<'_, '_>, right: &RationalRef<'_, '_>) -> Result<(u64, u64)> {
    let product = checked_add(component_bits(left), component_bits(right))
        .ok_or_else(|| Error::new(ErrorCode::RepresentationCapacityExceeded))?;
    let result = checked_add(product, 1)
        .ok_or_else(|| Error::new(ErrorCode::RepresentationCapacityExceeded))?;
    let workspace = checked_add(result, 1)
        .ok_or_else(|| Error::new(ErrorCode::RepresentationCapacityExceeded))?;
    Ok((result, workspace))
}

/// 根值至多 m=ceil(K/2) 位；余量槽需 m+2，覆盖约分的 m+1 位工作需求。
/// K 为输入分量最大位长，零同样规划且结果为 0/1。O(1)，无分配/共享写。
pub(crate) fn sqrt_bits(input: &RationalRef<'_, '_>) -> Result<(u64, u64)> {
    let result = checked_ceil_div(component_bits(input), 2)
        .ok_or_else(|| Error::new(ErrorCode::RepresentationCapacityExceeded))?;
    let workspace = checked_add(result, 2)
        .ok_or_else(|| Error::new(ErrorCode::RepresentationCapacityExceeded))?;
    Ok((result, workspace))
}

fn plan((result_bits, workspace_bits): (u64, u64)) -> Result<RationalOperationCapacity> {
    Ok(RationalOperationCapacity {
        result: NaturalCapacity::for_max_bits(result_bits)?,
        workspace: NaturalCapacity::for_max_bits(workspace_bits)?,
    })
}

/// 具名复合算法的共同槽许可；执行仍逐步核真实操作数，不以槽余量放宽原语。
pub(crate) fn operation_capacity_for_bits(result: u64, workspace: u64) -> Result<RationalOperationCapacity> {
    plan((result, workspace))
}

/// 为一对规范有理输入的任一加、减、乘、除预备两个输出和八个工作槽。
/// 每个输出许可 f+g+1 位、每个工作槽 f+g+2 位；统一布局容许连续复用。
/// 执行逐步按真实操作数取得底层许可，槽余量不放宽原语的数学范围。
/// O(1) 时间/空间，无申请、取消或共享可写状态；不检查除数非零。
/// 返回布局可表示的容量，分配和整调用预算由调用方在执行前完成。
pub fn rational_arithmetic_capacity(left: &RationalRef<'_, '_>, right: &RationalRef<'_, '_>) -> Result<RationalOperationCapacity> {
    plan(arithmetic_bits(left, right)?)
}

/// 为准确有理根规划两个 m 位输出和八个 m+2 位工作槽，m=ceil(K/2)。
/// 即使负数或非平方也先完成相同预检；O(1)，无分配/取消/共享写。
/// 规划不分类输入，执行仅在分子分母均完全平方时交付非负规范根。
pub fn rational_sqrt_capacity(input: &RationalRef<'_, '_>) -> Result<RationalOperationCapacity> {
    plan(sqrt_bits(input)?)
}
