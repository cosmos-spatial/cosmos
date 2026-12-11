use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::{BufferElement, BufferLayout, Building, LoanBuffer, OwnedBuffer};
use super::BudgetedBuffer;

impl<'a, T: BufferElement> BudgetedBuffer<'a, T, Building> {
    /// 从固定来源账目另取精确len容量，完整复制成功后才归还旧块。
    ///
    /// 入口取消先于满容量快捷成功；失败返回(Error,完整原Self)。原值、长度、
    /// 容量和来源保持；新块先完整清理再返回旧值，H保留真实历史。零长度
    /// 可归还旧载荷，仍保存原ledger；Frozen不提供此入口。
    ///
    /// 时间O(n)，n为有效元素数；新载荷为n*sizeof(T)，旧完整容量同时计峰值。
    /// 复制每段先取消、最多256元素，末段完成不额外轮询。无新增unsafe、
    /// 公开回调或阶段内扩容；清理不申请。调用方须先规划compact_control_cost，
    /// 本入口不签发完整准入；活跃loan/视图禁止消费self，并发由原生借用控制。
    pub fn try_compact(self, cancel: CancellationToken<'_>) -> core::result::Result<Self, (Error, Self)> {
        self.compact_with(cancel, OwnedBuffer::try_allocate)
    }

    /// 生产恒传零大小固定Memory函数项；私有测试接缝仅替换取得结果。
    /// 原owner仍存活，来源只从封闭release读取，不接收另一ledger参数。
    fn compact_with(self, cancel: CancellationToken<'_>, allocate: impl FnOnce(BufferLayout<T>) -> Result<OwnedBuffer<T, Building>>) -> core::result::Result<Self, (Error, Self)> {
        if cancel.is_cancelled() { return Err((Error::new(ErrorCode::Cancelled), self)); }
        if self.capacity() == self.len() { return Ok(self); }
        // 唯一前缀保持len<=capacity；capacity只来自BufferLayout受检u64输入，
        // 且owner不扩容/改写容量，所以len<=u64::MAX，此处转换精确。
        // 这依赖封闭owner来源，不允许推广为一般usize值的可截断换算。
        let len = self.len() as u64;
        let layout = match BufferLayout::for_capacity(len) {
            Ok(layout) => layout,
            Err(error) => return Err((error, self)),
        };
        let replacement = match Self::allocate_with(self.release.ledger, layout, allocate) {
            Ok(replacement) => replacement,
            Err(error) => return Err((error, self)),
        };
        self.complete_copy(replacement, cancel)
    }

    /// 生产及确定性取消测试共用的复制后缀与换手，只有全量完成才丢旧块。
    /// copied是固定Result槽；loan结束后才清理新owner，任何Err都先释放新块。
    fn complete_copy(self, mut replacement: Self, cancel: CancellationToken<'_>) -> core::result::Result<Self, (Error, Self)> {
        let copied = copy_remaining(self.as_slice(), &mut replacement.loan(), cancel);
        match copied {
            Err(error) => { drop(replacement); Err((error, self)) }
            Ok(()) => { drop(self); Ok(replacement) }
        }
    }
}

/// owner唯一前缀同时为进度；不保存可独立改写的第二份初始化长度。
/// 完成分支先于下轮轮询，故最后一段写完即成功；空工作不额外轮询。
fn copy_remaining<T: BufferElement>(source: &[T], destination: &mut LoanBuffer<'_, T>, cancel: CancellationToken<'_>) -> Result<()> {
    while destination.len() != source.len() { copy_step(source, destination, cancel)?; }
    Ok(())
}

/// 共用单步：先取消再核前缀/容量，每段至多256元素，逐项写后即增长owner。
/// 只读源且不存在冲突借用，剩余差及段尾和已证明可表示；无申请/回调。
fn copy_step<T: BufferElement>(source: &[T], destination: &mut LoanBuffer<'_, T>, cancel: CancellationToken<'_>) -> Result<()> {
    if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
    if destination.len() > source.len() || source.len() > destination.capacity() {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let end = destination.len() + core::cmp::min(source.len() - destination.len(), 256);
    while destination.len() < end { destination.append(source[destination.len()])?; }
    Ok(())
}

#[cfg(test)]
#[path = "compact_contract.rs"]
mod contract;
