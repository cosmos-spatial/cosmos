use core::marker::PhantomData;
use core::mem::MaybeUninit;

use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

use crate::{BufferElement, Building, Frozen, prefix};

/// 在已合法准备的独占切片上维护已初始化前缀，不拥有或释放存储。
///
/// 始终保持 `initialized <= storage.len()`，且仅 `[0, initialized)` 可读。
/// 字段私有，追加和填充先写值再扩前缀，缩短只删去可读尾部。合法来源切片
/// 已建立对齐、容量与排他性；上层仍负责准备及计量真实存储。
///
/// 原生移动完整转交借用与长度；无 Clone、Copy、Default 或 Drop 修复。
/// `forget` 不留下解锁、补初始化或登记清理责任；相关存储及视图仍遵守
/// 原生借用规则。并发访问只由 Rust 引用权限控制，无隐藏共享状态。
pub struct Buffer<'a, T: BufferElement, State> {
    storage: &'a mut [MaybeUninit<T>],
    initialized: usize,
    state: PhantomData<State>,
}

impl<T: BufferElement, State> Buffer<'_, T, State> {
    /// 已建立且可读的元素数；时间、额外空间 O(1)，无分配或 panic。
    pub fn len(&self) -> usize {
        self.initialized
    }

    /// 完整借用容量；缩短和封存不释放容量。时间、额外空间 O(1)。
    pub fn capacity(&self) -> usize {
        self.storage.len()
    }

    /// 当前前缀是否为空；时间、额外空间 O(1)，无分配或 panic。
    pub fn is_empty(&self) -> bool {
        self.initialized == 0
    }

    /// 按值读取前缀内的元素；越界返回 IIV 且不改变缓冲。
    ///
    /// 时间、额外空间 O(1)，无分配或 panic；错误上下文均缺省。
    pub fn read(&self, index: usize) -> Result<T> {
        self.as_slice().get(index).copied()
            .ok_or_else(|| Error::new(ErrorCode::InternalInvariantViolation))
    }

    /// 仅借出初始化前缀，返回寿命绑定此次 self 借用。
    ///
    /// 时间、额外空间 O(1)，无分配或 panic；活跃视图阻止冲突修改和移动。
    /// 子范围和分割直接使用标准受检切片接口；不导出未初始化尾部。
    pub fn as_slice(&self) -> &[T] {
        self.initialized_prefix()
    }

    /// 将唯一长度事实对应的已初始化前缀转换为共享切片。
    fn initialized_prefix(&self) -> &[T] {
        prefix::as_slice(self.storage, self.initialized)
    }
}

impl<'a, T: BufferElement> Buffer<'a, T, Building> {
    /// 借用预备的合法存储，建立长度 0；不读取或清零任何槽。
    ///
    /// 时间、额外空间 O(1)，无分配或 panic。来源切片须在整个借用期间存活；
    /// 容量可以为零。本入口不从裸地址建立引用，不取得分配或释放权限。
    pub fn new(storage: &'a mut [MaybeUninit<T>]) -> Self {
        Self { storage, initialized: 0, state: PhantomData }
    }

    /// 仅独占借出已初始化前缀，返回寿命绑定此次可变 self 借用。
    ///
    /// 安全写入仍留下合法 T；不允许扩长或访问尾部。时间、额外空间 O(1)，
    /// 无分配或 panic；活跃视图阻止其他冲突访问、改变长度与封存。
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        self.initialized_prefix_mut()
    }

    /// 追加一个合法值；成功先写值再扩前缀，满容量返回表示容量错误且原状保持。
    ///
    /// 时间、额外空间 O(1)，无分配或 panic；错误上下文均缺省。
    pub fn append(&mut self, value: T) -> Result<()> {
        prefix::append(self.storage, &mut self.initialized, value)
    }

    /// 将可读前缀缩短到 new_len；大于当前长度返回 IIV，原状保持。
    ///
    /// 旧尾字节不擦除且不可读，后续扩展须重新写入。元素无 Drop，故时间、
    /// 额外空间 O(1)，无分配或 panic；本操作不释放容量。
    pub fn truncate(&mut self, new_len: usize) -> Result<()> {
        prefix::truncate(&mut self.initialized, new_len)
    }

    /// 将 `[旧长度, target)` 填为 value，已有前缀保持。
    ///
    /// 每步先观察取消，再检查 target；入口取消优先于错误参数，即使无需写入
    /// 也执行一次检查。target 小于长度返回 IIV，大于容量返回表示容量错误。
    /// 取消保留准确完成前缀；每段最多 256 次标量写入，无段中取消点，最后一段
    /// 完成后直接成功，不额外轮询。256 是工作步数界，不是响应时延保证。
    ///
    /// 写入数 N = target - 旧长度；时间 O(N)，额外空间 O(1)，无分配或 panic。
    /// 空扩展为 O(1)。错误上下文均缺省；不发布任何上层已完成结果。
    pub fn fill_to(&mut self, target: usize, value: T, cancellation: CancellationToken<'_>) -> Result<()> {
        prefix::fill_to(self.storage, &mut self.initialized, target, value, cancellation)
    }

    /// 核对完整长度后按值封存；不相等返回 IIV 及完整原 Builder。
    ///
    /// 成功完整转交同一存储与初始化事实，Frozen 无写入口或 thaw。失败可继续
    /// 构建。时间、额外空间 O(1)，无分配或 panic；封存不代表结构正确或发布。
    pub fn freeze(self, expected_len: usize) -> core::result::Result<Buffer<'a, T, Frozen>, (Error, Self)> {
        if self.initialized != expected_len {
            return Err((Error::new(ErrorCode::InternalInvariantViolation), self));
        }
        Ok(Buffer { storage: self.storage, initialized: self.initialized, state: PhantomData })
    }

    /// 生产与合同验证共用的单步：先确认停止/参数，再进行至多 256 次写入。
    ///
    /// 一旦确认参数错误便立即返回，不以迟到取消覆盖。差与和仅在
    /// `initialized <= target <= capacity` 后计算，故末端与逐项递增均不溢出。
    /// 无用户回调、段中取消或分配；每次写完才扩长度，所有出口保持前缀事实。
    #[cfg(test)]
    fn fill_step(&mut self, target: usize, value: T, cancellation: CancellationToken<'_>) -> Result<()> {
        prefix::fill_step(self.storage, &mut self.initialized, target, value, cancellation)
    }

    /// 将唯一长度事实对应的已初始化前缀转换为独占切片。
    fn initialized_prefix_mut(&mut self) -> &mut [T] {
        prefix::as_mut_slice(self.storage, self.initialized)
    }
}

#[cfg(test)]
#[path = "contract.rs"]
mod contract;
