use crate::error::{capacity_error, observe};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

/// 私有不断尾追加暂存。所有索引保持位置，扩容时两份实际存储同时受同一账目限制。
pub(super) struct Buffer<'l, T> {
    scratch: BudgetedScratch<'l, T>,
    ledger: &'l ResourceLedger,
    capacity: usize,
}

impl<'l, T: Copy> Buffer<'l, T> {
    pub(super) fn new(ledger: &'l ResourceLedger, capacity: usize) -> Result<Self> {
        Ok(Self { scratch: BudgetedScratch::try_allocate(ledger, capacity)?, ledger, capacity })
    }

    pub(super) fn as_slice(&self) -> &[T] { self.scratch.as_slice() }

    pub(super) fn as_mut_slice(&mut self) -> &mut [T] { self.scratch.as_mut_slice() }

    pub(super) fn len(&self) -> usize { self.as_slice().len() }

    /// @brief 追加得出新的稳定位置。
    /// @complexity 含定容增长的摊销 O(1)，增长时最坏时间 O(N)，N 为活动长度。
    pub(super) fn push(&mut self, value: T, cancel: CancellationToken<'_>) -> Result<usize> {
        let index = self.len();
        self.reserve(1, cancel)?;
        self.scratch.push(value)?;
        Ok(index)
    }

    pub(super) fn extend(&mut self, values: &[T], cancel: CancellationToken<'_>) -> Result<()> {
        self.reserve(values.len(), cancel)?;
        for chunk in values.chunks(256) {
            observe(cancel)?;
            for &value in chunk { self.scratch.push(value)?; }
        }
        Ok(())
    }

    fn reserve(&mut self, extra: usize, cancel: CancellationToken<'_>) -> Result<()> {
        observe(cancel)?;
        let required = self.len().checked_add(extra).ok_or_else(capacity_error)?;
        if required <= self.capacity {
            return Ok(());
        }
        let capacity = required.checked_next_power_of_two().ok_or_else(capacity_error)?;
        let mut resized = BudgetedScratch::try_allocate(self.ledger, capacity)?;
        for chunk in self.as_slice().chunks(256) {
            observe(cancel)?;
            for &value in chunk { resized.push(value)?; }
        }
        self.scratch = resized;
        self.capacity = capacity;
        Ok(())
    }
}

pub(super) fn filled<'l, T: Copy>(
    ledger: &'l ResourceLedger, count: usize, value: T, cancel: CancellationToken<'_>,
) -> Result<BudgetedScratch<'l, T>> {
    let mut output = BudgetedScratch::try_allocate(ledger, count)?;
    for i in 0..count {
        if i % 256 == 0 { observe(cancel)?; }
        output.push(value)?;
    }
    Ok(output)
}
