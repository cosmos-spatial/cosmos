use core::marker::PhantomData;

use cosmos_foundation::{Error, ErrorCode, Result};
use crate::{BufferElement, BufferLayout, Building, Frozen, LoanBuffer, prefix};
use crate::raw::RawAllocation;

/// 唯一拥有固定System块与初始化长度；State只控制可写能力。
///
/// 始终initialized<=capacity且前缀每槽已写合法T。无自引用、Clone/Copy、
/// 裸指针导出、into_raw、thaw或自身Drop；字段完整按值转交。Raw唯一释放，
/// T无Drop，不读取未初始化尾部。!Send/!Sync来自Raw的NonNull。
pub struct OwnedBuffer<T: BufferElement, State> {
    raw: RawAllocation<T>,
    initialized: usize,
    state: PhantomData<State>,
}

impl<T: BufferElement, State> OwnedBuffer<T, State> {
    /// 精确可读元素数；O(1)，无申请、panic或外部调用。
    pub fn len(&self) -> usize { self.initialized }
    /// 完整申请容量；截短与冻结均不改变，O(1)。
    pub fn capacity(&self) -> usize { self.raw.capacity() }
    /// 是否没有可读元素；O(1)，不表示没有占用存储。
    pub fn is_empty(&self) -> bool { self.initialized == 0 }
    /// 完整请求字节；零容量为零，控制对象成本另计，O(1)。
    pub fn allocation_bytes(&self) -> u64 { self.raw.allocation_bytes() }

    /// 按值读取前缀，越界返回IIV且原状保持；O(1)，无申请或panic。
    pub fn read(&self, index: usize) -> Result<T> {
        self.as_slice().get(index).copied()
            .ok_or_else(|| Error::new(ErrorCode::InternalInvariantViolation))
    }

    /// 仅借出初始化前缀；寿命绑定此次共享借用，O(1)，无申请。
    /// Raw先独立证明共享裸切片前件，再由共用初始化归纳转换前缀；
    /// 活跃视图禁止冲突写入、移动和释放，允许多个共享读取。
    pub fn as_slice(&self) -> &[T] {
        prefix::as_slice(self.raw.storage(), self.initialized)
    }
}

impl<T: BufferElement> OwnedBuffer<T, Building> {
    /// 固定System申请完整Layout，成功长度0；null返回AllocationFailed。
    /// 零容量不调用平台申请/释放。控制O(1)，实际平台延迟无固定上界；
    /// 无用户回调，不执行全局默认分配器或handle_alloc_error。
    pub fn try_allocate(layout: BufferLayout<T>) -> Result<Self> {
        RawAllocation::try_allocate(layout)
    }

    pub(crate) fn from_allocation(raw: RawAllocation<T>) -> Self {
        Self { raw, initialized: 0, state: PhantomData }
    }

    /// 同时独占借出存储和唯一长度；O(1)，无申请或析构回写。
    /// forget loan后owner立即保留已完成前缀；派生视图仍受原生借用约束。
    pub fn loan(&mut self) -> LoanBuffer<'_, T> {
        LoanBuffer::new(self.raw.storage_mut(), &mut self.initialized)
    }

    /// 核对长度后交接同块；失败IIV返回完整原owner，可继续构建。
    /// 成功不复制、申请、释放或缩容量；O(1)，无回调或panic。
    /// Frozen只限制写能力，不代表结构Checker或发布资格。
    pub fn freeze(self, expected_len: usize) -> core::result::Result<OwnedBuffer<T, Frozen>, (Error, Self)> {
        if self.initialized != expected_len {
            return Err((Error::new(ErrorCode::InternalInvariantViolation), self));
        }
        Ok(OwnedBuffer { raw: self.raw, initialized: self.initialized, state: PhantomData })
    }
}

#[cfg(test)]
#[path = "owned_contract.rs"]
mod contract;
