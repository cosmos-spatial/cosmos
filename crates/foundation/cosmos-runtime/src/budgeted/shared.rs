use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_memory::{BufferElement, Frozen, PreparedControl, SharedBuffer, SharedControlLayout};
use crate::{LiveCharge, ResourceLedger};
use super::{BudgetedBuffer, PendingGuard};

/// owner完整销毁之后才释放两笔Live；合法control始终存在，payload仅零时缺省。
/// Option只供一次移交消费，无公开清空或任意退款路径。
pub(super) struct ReleasePrepared<'a> {
    ledger: &'a ResourceLedger,
    payload: Option<LiveCharge<'a>>,
    control: Option<LiveCharge<'a>>,
}

impl Drop for ReleasePrepared<'_> {
    fn drop(&mut self) {
        if let Some(payload) = self.payload.take() { payload.release(); }
        if let Some(control) = self.control.take() { control.release(); }
    }
}

/// 仍属于调用内、未发布的完整结果；声明顺序使owner先释放两块，再退费用。
/// 无Clone/Copy/Drop/解封或裸地址出口；借用ledger且Unique保持!Send/!Sync。
/// forget只同时留存存储与费用，不能恢复可用额度，不代表独立检查通过。
pub struct PreparedResult<'a, T: BufferElement> {
    owner: cosmos_memory::UniqueShared<T>,
    release: ReleasePrepared<'a>,
}

impl<'a, T: BufferElement> BudgetedBuffer<'a, T, Frozen> {
    /// 从原固定ledger锁控制费用后取得控制块；失败返回错误与完整原Self。
    ///
    /// 原载荷保持计费且不复制、不退费。成功后无失败地complete控制费用、
    /// attach原owner与两笔责任；null撤Pending，H保留真实历史高水。
    /// O(1)库内控制工作，平台取得/释放延迟不设界；无回调或默认分配器。
    /// 调用前须规划shared_result_control_cost及原载荷+完整控制动态峰值。
    pub fn try_prepare_shared(self) -> core::result::Result<PreparedResult<'a, T>, (Error, Self)> {
        self.prepare_with(PreparedControl::try_allocate)
    }

    /// 生产固定零大小Memory函数项；测试仅替换取得结果，不开放Provider。
    fn prepare_with(self, allocate: impl FnOnce(SharedControlLayout<T>) -> Result<PreparedControl<T>>) -> core::result::Result<PreparedResult<'a, T>, (Error, Self)> {
        let layout = match SharedControlLayout::for_type() {
            Ok(layout) => layout,
            Err(error) => return Err((error, self)),
        };
        let pending = match self.release.ledger.lock(layout.allocation_bytes()) {
            Ok(pending) => PendingGuard { ledger: self.release.ledger, pending: Some(pending) },
            Err(error) => return Err((error, self)),
        };
        match allocate(layout) {
            Err(error) => Err((error, self)),
            Ok(control) => {
                // 控制已存在且可接管；以下无申请、失败、用户回调或业务步骤。
                let BudgetedBuffer { owner, mut release } = self;
                let mut control_release = pending.complete();
                Ok(PreparedResult {
                    owner: control.attach(owner),
                    release: ReleasePrepared {
                        ledger: release.ledger,
                        payload: release.live.take(),
                        control: control_release.live.take(),
                    },
                })
            }
        }
    }
}

impl<T: BufferElement> PreparedResult<'_, T> {
    /// 仅借出封存前缀，O(1)，寿命绑定当前借用，不可逃出调用内owner。
    pub fn as_slice(&self) -> &[T] { self.owner.as_slice() }
    pub fn len(&self) -> usize { self.owner.len() }
    pub fn is_empty(&self) -> bool { self.owner.is_empty() }
    pub fn capacity(&self) -> usize { self.owner.capacity() }
    pub fn payload_allocation_bytes(&self) -> u64 { self.owner.payload_allocation_bytes() }
    pub fn control_allocation_bytes(&self) -> u64 { self.owner.control_allocation_bytes() }
    /// 原载荷加完整控制字节，不包括外层控制槽；O(1)，无计费变更。
    pub fn allocation_bytes(&self) -> u64 { self.owner.allocation_bytes() }

    /// 只用于实际入口最后无失败返回段；此前须完成所属独立检查、清理其他
    /// 临时资源和最终取消裁决。此资源操作自身不签发结构或几何结论。
    ///
    /// 先完整核ledger Open、P=0、control存在、两笔具体来源与U等式；
    /// 失败返回完整Self，账目和责任保持可重试。成功消费两笔receipt并设
    /// ClosedWithResult，不release、不减U/H；紧接无失败移交无ledger的
    /// SharedBuffer。禁止收口后继续可失败业务。O(1)，无申请或回调。
    pub fn finish_for_return(mut self) -> core::result::Result<SharedBuffer<T>, (Error, Self)> {
        match self.release.ledger.close_with_result(&mut self.release.payload, &mut self.release.control) {
            Err(error) => Err((error, self)),
            Ok(()) => Ok(self.owner.into_shared()),
        }
    }

    /// 将同一具体账目上的三份冻结结果原子移交。调用方须已完成独立检查、
    /// 释放其他暂存并作最终取消裁决。
    ///
    /// 核对失败返回全部原所有者和错误，维持账目和清理责任。成功只关闭
    /// 一次账目，保留用量和高水位，原载荷按输入顺序变为可独立释放的共享
    /// 缓冲。时间和控制空间均为 O(1)，无申请、复制或外部回调。
    pub fn finish_three_for_return(results: [Self; 3]) -> core::result::Result<[SharedBuffer<T>; 3], (Error, [Self; 3])> {
        Self::finish_batch(results)
    }

    /// 同账移交已检的四份冻结结果，例如面积、余线、孤点和同次绑定的原号目录。
    /// 前件、逐项来源核对、失败时保留全部责任和返回顺序同三份入口。
    pub fn finish_four_for_return(results: [Self; 4]) -> core::result::Result<[SharedBuffer<T>; 4], (Error, [Self; 4])> {
        Self::finish_batch(results)
    }

    /// 按输入顺序原子移交同一账目上的两份已检冻结结果。
    /// 前置清理、取消观察、成功交付与失败保持沿用三结果入口的资源合同。
    pub fn finish_two_for_return(results: [Self; 2]) -> core::result::Result<[SharedBuffer<T>; 2], (Error, [Self; 2])> {
        Self::finish_batch(results)
    }

    fn finish_batch<const N: usize>(mut results: [Self; N]) -> core::result::Result<[SharedBuffer<T>; N], (Error, [Self; N])> {
        let Some(first) = results.first() else {
            return Err((Error::new(ErrorCode::InternalInvariantViolation), results));
        };
        let ledger = first.release.ledger;
        if results.iter().any(|owner| !core::ptr::eq(ledger, owner.release.ledger)) {
            return Err((Error::new(ErrorCode::InternalInvariantViolation), results));
        }
        let charges = results.each_mut().map(|owner| (&mut owner.release.payload, &mut owner.release.control));
        match ledger.close_with_results(charges) {
            Err(error) => Err((error, results)),
            Ok(()) => Ok(results.map(|owner| owner.owner.into_shared())),
        }
    }
}

#[cfg(test)]
#[path = "shared_contract.rs"]
mod contract;
