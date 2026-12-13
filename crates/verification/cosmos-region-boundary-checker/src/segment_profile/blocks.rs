//! 顺序追加的定容块。实际行数决定申请量，旧行在追加时不搬迁。
use crate::error::{capacity_error, rejected, require};
use cosmos_foundation::Result;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

pub(super) const FIRST: usize = 4;
// 每批至多 u32::MAX 份，每份最多 u8::MAX 行，含首末行时仍有 J+4 < 2^40。
const SLOTS: usize = (u32::BITS + u8::BITS) as usize;

pub(super) struct Rows<'l, T> {
    blocks: [Option<BudgetedScratch<'l, T>>; SLOTS],
    used: usize,
    limit: usize,
    ledger: &'l ResourceLedger,
}

/// 位置 j 在容量为 w 的块中，起始行是 w−4。整段连续前缀只在最后一块可能有余量。
/// 返回块号、块内行号、未截短容量。取最高位只用于整数索引。
fn locate(j: usize) -> Result<(usize, usize, usize)> {
    let key = j.checked_add(FIRST).ok_or_else(capacity_error)?;
    let top = key.ilog2();
    let width = 1usize << top;
    Ok(((top - FIRST.ilog2()) as usize, key - width, width))
}

impl<'l, T: Copy> Rows<'l, T> {
    pub(super) fn new(ledger: &'l ResourceLedger, limit: usize) -> Self {
        Self {
            blocks: [const { None }; SLOTS], used: 0, limit, ledger,
        }
    }

    pub(super) fn len(&self) -> usize { self.used }

    /// 只在首次进入新块时申请。错误由整次调用回收，不借出可变前缀。
    /// 定位和写入为 O(1)，总容量不超过给定上界，所有权随本次账目结束。
    pub(super) fn append(&mut self, row: T) -> Result<()> {
        require(self.used < self.limit)?;
        let (slot, offset, width) = locate(self.used)?;
        let block = self.blocks.get_mut(slot).ok_or_else(capacity_error)?;
        if block.is_none() {
            require(offset == 0)?;
            let count = width.min(self.limit - self.used);
            *block = Some(BudgetedScratch::try_allocate(self.ledger, count)?);
        }
        let block = block.as_mut().ok_or_else(rejected)?;
        require(block.as_slice().len() == offset)?;
        block.push(row)?;
        self.used += 1;
        Ok(())
    }

    pub(super) fn get(&self, j: usize) -> Result<T> {
        let (slot, offset, _) = locate(j)?;
        let block = self.blocks.get(slot).and_then(Option::as_ref).ok_or_else(rejected)?;
        block.as_slice().get(offset).copied().ok_or_else(rejected)
    }

    #[cfg(test)]
    pub(super) fn test_block(&mut self, slot: usize) -> &mut [T] {
        self.blocks[slot].as_mut().unwrap().as_mut_slice()
    }
}
