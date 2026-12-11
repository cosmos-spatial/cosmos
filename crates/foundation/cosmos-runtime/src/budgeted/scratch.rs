use super::{PendingGuard, ReleaseAfterOwner};
use crate::{LedgerState, ResourceLedger};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::{BufferElement, TypedScratch, typed_scratch_allocation_bytes};

/// 定容调用暂存。字段顺序保证先真实归还 System 存储，再退回同一账目费用。
/// 忘记 owner 会同时保留存储和费用。无共享、原始地址或发布入口。
pub struct BudgetedScratch<'a, T> {
    owner: TypedScratch<T>,
    _release: ReleaseAfterOwner<'a>,
}

impl<'a, T> BudgetedScratch<'a, T> {
    /// 在 System 实际申请之前锁定完整请求。外层计入实际活跃的控制对象及借用。
    pub fn try_allocate(ledger: &'a ResourceLedger, capacity: usize) -> Result<Self> {
        if ledger.snapshot().state != LedgerState::Open {
            return Err(Error::new(ErrorCode::InternalInvariantViolation));
        }
        let bytes = typed_scratch_allocation_bytes::<T>(capacity)?;
        let pending = if bytes == 0 { None } else { Some(ledger.lock(bytes)?) };
        let guard = PendingGuard { ledger, pending };
        let owner = TypedScratch::try_allocate(capacity)?;
        Ok(Self { owner, _release: guard.complete() })
    }

    pub fn push(&mut self, value: T) -> Result<()> { self.owner.push(value) }

    pub fn as_slice(&self) -> &[T] { self.owner.as_slice() }

    pub fn as_mut_slice(&mut self) -> &mut [T] { self.owner.as_mut_slice() }
}

impl<'a, T: BufferElement> BudgetedScratch<'a, T> {
    /// @brief 获得同一账目中已完全初始化的定容暂存。
    /// @pre 调用方已计入固定控制，账目须为 Open。即使容量为零也先观察取消。
    /// @post 完整请求只计费一次。任一失败原样返回，已取得的存储先归还、再退账。
    /// @complexity O(N) 次写入，N 为容量。每段最多 256 元素，额外控制 O(1)。
    /// @thread_safety 账目和 owner 沿原入口的独占规则，无共享工作区。
    pub fn try_allocate_filled(
        ledger: &'a ResourceLedger,
        capacity: usize,
        value: T,
        cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        if cancel.is_cancelled() {
            return Err(Error::new(ErrorCode::Cancelled));
        }
        let mut scratch = Self::try_allocate(ledger, capacity)?;
        scratch.owner.fill_to(capacity, value, cancel)?;
        Ok(scratch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cosmos_foundation::CancellationState;

    #[test]
    fn filled_scratch_checks_cancellation_and_charges_one_complete_owner() {
        let cancelled = CancellationState::new();
        cancelled.request_cancel();
        let bytes = 4 * 513;
        let fixed = 4096;
        let limit = fixed + bytes;
        let ledger = ResourceLedger::new(0, fixed, limit, limit).unwrap();
        let make = |count, token| BudgetedScratch::try_allocate_filled(&ledger, count, 23u32, token);
        assert_eq!(make(0, cancelled.token()).err().unwrap().code, ErrorCode::Cancelled);
        assert_eq!(make(513, cancelled.token()).err().unwrap().code, ErrorCode::Cancelled);
        assert_eq!(ledger.snapshot().high_water, fixed);
        let scratch = make(513, CancellationToken::empty()).unwrap();
        assert_eq!(scratch.as_slice(), [23; 513]);
        assert_eq!(ledger.snapshot().used, limit);
        assert_eq!(ledger.snapshot().pending, 0);
        assert_eq!(ledger.snapshot().high_water, limit);
        drop(scratch);
        assert_eq!(ledger.snapshot().used, fixed);

        let tight = ResourceLedger::new(0, fixed, limit - 1, limit - 1).unwrap();
        let failure = BudgetedScratch::try_allocate_filled(&tight, 513, 0u32, CancellationToken::empty());
        assert_eq!(failure.err().unwrap().code, ErrorCode::BudgetExceeded);
        assert_eq!(tight.snapshot().used, fixed);
        assert_eq!(tight.snapshot().pending, 0);
    }
}
