use crate::{BufferElement, prefix, raw::{RawAllocation, scratch_layout}};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use core::marker::PhantomData;

/// @brief 规划具名调用内暂存的完整 System 请求。拒绝零大小元素和带析构责任的元素。
pub fn typed_scratch_allocation_bytes<T>(capacity: usize) -> Result<u64> {
    u64::try_from(scratch_layout::<T>(capacity)?.size()).map_err(|_| Error::new(ErrorCode::RepresentationCapacityExceeded))
}

/// 非共享的定容调用暂存。其前缀是唯一的初始化事实，可保存借用描述符。
/// 不签发长期存储、冻结或发布权限。完整布局与控制由外层 Runtime 计量。
pub struct TypedScratch<T> {
    allocation: RawAllocation<T>,
    initialized: usize,
    values: PhantomData<T>,
}

impl<T> TypedScratch<T> {
    pub fn try_allocate(capacity: usize) -> Result<Self> {
        Ok(Self {
            allocation: RawAllocation::allocate_scratch(capacity)?,
            initialized: 0,
            values: PhantomData,
        })
    }

    /// 单槽写入完成后才增加前缀；超容保留原前缀和容量。无申请或回调。
    pub fn push(&mut self, value: T) -> Result<()> {
        prefix::append(self.allocation.storage_mut(), &mut self.initialized, value)
    }

    /// 访问已初始化前缀。视图结束前 owner 不能释放；未初始化区域保持不可见。
    pub fn as_slice(&self) -> &[T] {
        prefix::as_slice(self.allocation.storage(), self.initialized)
    }

    /// 独占访问同一已初始化前缀。槽中可替换 T，不能将其标成未初始化。
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        prefix::as_mut_slice(self.allocation.storage_mut(), self.initialized)
    }
}

impl<T: BufferElement> TypedScratch<T> {
    /// @brief 以相同值填充到目标前缀长度，可读区只包含已经写入的元素。
    /// @post 取消保留已完成前缀，下一次可从该处继续；越界或试图缩短时保持原前缀。
    /// @complexity O(N) 时间，N 为新增元素数。每段最多 256 元素，O(1) 额外空间，无分配。
    pub fn fill_to(&mut self, target: usize, value: T, cancel: CancellationToken<'_>) -> Result<()> {
        prefix::fill_to(self.allocation.storage_mut(), &mut self.initialized, target, value, cancel)
    }
}

#[cfg(test)]
#[path = "scratch_contract.rs"]
mod tests;
