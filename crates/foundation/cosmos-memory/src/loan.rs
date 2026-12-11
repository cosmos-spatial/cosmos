use core::mem::MaybeUninit;

use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use crate::{BufferElement, prefix};

/// 独占借用同一owner的存储与唯一初始化长度，不拥有或释放存储。
///
/// 无Drop回写、Clone/Copy或freeze；每个写步骤直接维护owner事实，forget
/// 不丢前缀。活跃loan/派生视图阻止owner冲突访问、移动和冻结；无隐藏共享。
pub struct LoanBuffer<'a, T: BufferElement> {
    storage: &'a mut [MaybeUninit<T>],
    initialized: &'a mut usize,
}

impl<'a, T: BufferElement> LoanBuffer<'a, T> {
    pub(crate) fn new(storage: &'a mut [MaybeUninit<T>], initialized: &'a mut usize) -> Self {
        Self { storage, initialized }
    }

    /// 当前精确初始化长度；O(1)，无申请或panic。
    pub fn len(&self) -> usize { *self.initialized }
    /// 完整借用容量；O(1)，不签发取得或释放权限。
    pub fn capacity(&self) -> usize { self.storage.len() }
    /// 前缀是否为空；O(1)。
    pub fn is_empty(&self) -> bool { *self.initialized == 0 }

    /// 按值读取前缀内元素；越界IIV，O(1)，无申请或panic。
    pub fn read(&self, index: usize) -> Result<T> {
        self.as_slice().get(index).copied()
            .ok_or_else(|| Error::new(ErrorCode::InternalInvariantViolation))
    }

    /// 共享借出准确前缀；寿命绑定此次self借用，O(1)。
    pub fn as_slice(&self) -> &[T] { prefix::as_slice(self.storage, *self.initialized) }
    /// 独占借出准确前缀；合法T写入保持初始化，视图禁止冲突操作，O(1)。
    pub fn as_mut_slice(&mut self) -> &mut [T] { prefix::as_mut_slice(self.storage, *self.initialized) }

    /// 先写合法值再更新owner长度；满容量返回表示容量错误，原状保持。
    /// O(1)时间/额外空间，无申请、panic或回调。
    pub fn append(&mut self, value: T) -> Result<()> { prefix::append(self.storage, self.initialized, value) }

    /// 只缩短前缀，不释放容量或擦旧尾；扩长返回IIV且保持原状，O(1)。
    pub fn truncate(&mut self, new_len: usize) -> Result<()> { prefix::truncate(self.initialized, new_len) }

    /// 填充到target：每步先取消再参数、至多256写入，末段不额外轮询。
    /// 入口取消优先于非法target/空工作；target<长度为IIV，超容量为表示
    /// 容量错误。取消保持准确完成前缀。写N个元素O(N)时间/O(1)额外空间，
    /// 无分配/回调；256是工作界而非响应时延。错误上下文均为空。
    pub fn fill_to(&mut self, target: usize, value: T, cancellation: CancellationToken<'_>) -> Result<()> {
        prefix::fill_to(self.storage, self.initialized, target, value, cancellation)
    }
}
