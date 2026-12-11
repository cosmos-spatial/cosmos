//! 借用式有理运算的八槽工作区及共同写前检查。
use crate::{NaturalCapacity, RationalOperationCapacity};
use cosmos_foundation::{Error, ErrorCode, Result};

/// 调用方已初始化的八个独占幅值区，对应设计 §4.1 的 R0～R7。
/// 各槽互不重叠且不交活输入/输出；只借用，不申请、保存 owner 或转移释放责任。
/// 成功结果不借这些槽；失败后槽内容不构成数值结果，结束失败路径后可重新用于新运算。
/// 同一工作区一次只供一个调用独占；不同工作区间没有共享可写状态。
pub struct RationalWorkspace<'a> {
    pub r0: &'a mut [u32],
    pub r1: &'a mut [u32],
    pub r2: &'a mut [u32],
    pub r3: &'a mut [u32],
    pub r4: &'a mut [u32],
    pub r5: &'a mut [u32],
    pub r6: &'a mut [u32],
    pub r7: &'a mut [u32],
}

impl RationalWorkspace<'_> {
    /// 临时重借同一组独占槽，便于连续串行调用。矩阵布局及所有权不变。
    /// O(1) 时间和控制空间，无存储初始化、申请或共享写。
    pub fn reborrow(&mut self) -> RationalWorkspace<'_> {
        crate::quadratic_workspace::reborrow(self)
    }
}

/// 先核两种数学许可，再核十片的完整初始化长度；不足为既有库内前件错误。
/// 只读取描述，不读写元素；O(1)，无分配或权限转移。取消由执行入口优先观察。
pub(crate) fn check_operation_storage(
    numerator_output: &[u32],
    denominator_output: &[u32],
    workspace: &RationalWorkspace<'_>,
    capacity: &RationalOperationCapacity,
    required_result_bits: u64,
    required_workspace_bits: u64,
) -> Result<()> {
    let result = capacity.result_capacity();
    let work = capacity.workspace_capacity();
    if result.max_bits() < required_result_bits || work.max_bits() < required_workspace_bits {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    check_length(numerator_output, result)?;
    check_length(denominator_output, result)?;
    for slot in [
        &*workspace.r0, &*workspace.r1, &*workspace.r2, &*workspace.r3,
        &*workspace.r4, &*workspace.r5, &*workspace.r6, &*workspace.r7,
    ] {
        check_length(slot, work)?;
    }
    Ok(())
}

fn check_length(slot: &[u32], capacity: &NaturalCapacity) -> Result<()> {
    if slot.len() < capacity.limb_capacity() {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    Ok(())
}
