use super::super::{encode::Writer, numbers::Record};
use crate::error::{capacity_error, observe, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::ops::Range;

/// 同一账目的可复用连续暂存，逻辑长度与已初始化容量分离。
pub(super) struct Store<'l, T: Copy> {
    words: BudgetedScratch<'l, T>,
    len: usize,
    ledger: &'l ResourceLedger,
}

impl<'l, T: Copy> Store<'l, T> {
    pub(super) fn new(ledger: &'l ResourceLedger) -> Result<Self> {
        Ok(Self { words: BudgetedScratch::try_allocate(ledger, 0)?, len: 0, ledger })
    }

    /// 增长时同时计入两份 owner，按块观察取消，原偏移保持。
    fn space(&mut self, count: usize, filler: T, cancel: CancellationToken<'_>) -> Result<&mut [T]> {
        let end = self.len.checked_add(count).ok_or_else(capacity_error)?;
        u32::try_from(end).map_err(|_| capacity_error())?;
        if end > self.words.as_slice().len() {
            let limit = self.words.as_slice().len().saturating_mul(2).min(u32::MAX as usize);
            let mut larger = BudgetedScratch::try_allocate(self.ledger, end.max(limit))?;
            for chunk in self.as_slice().chunks(256) {
                observe(cancel)?;
                for &item in chunk { larger.push(item)?; }
            }
            for i in self.len..end.max(limit) {
                if i % 256 == 0 { observe(cancel)?; }
                larger.push(filler)?;
            }
            self.words = larger;
        }
        let start = self.len;
        self.len = end;
        Ok(&mut self.words.as_mut_slice()[start..end])
    }

    pub(super) fn push(&mut self, item: T, cancel: CancellationToken<'_>) -> Result<()> {
        self.space(1, item, cancel)?[0] = item;
        Ok(())
    }

    pub(super) fn as_slice(&self) -> &[T] { &self.words.as_slice()[..self.len] }
    pub(super) fn as_mut_slice(&mut self) -> &mut [T] { &mut self.words.as_mut_slice()[..self.len] }
    pub(super) fn clear(&mut self) { self.len = 0; }
    pub(super) fn truncate(&mut self, len: usize) { self.len = len; }
}

#[derive(Clone, Copy)]
pub(super) struct Key { start: u32, end: u32 }

impl Store<'_, u32> {
    pub(super) fn append(
        &mut self, cancel: CancellationToken<'_>, encode: impl Fn(&mut Writer<'_, '_>) -> Result<()>,
    ) -> Result<Key> {
        let mut measure = Writer::new(None, 0, cancel);
        encode(&mut measure)?;
        let (_, words) = measure.finish()?;
        let start = self.len;
        let window = self.space(words, 0, cancel)?;
        let mut writer = Writer::new(Some(window), 0, cancel);
        encode(&mut writer)?;
        require(writer.finish()?.1 == words)?;
        Ok(Key { start: start as u32, end: self.len as u32 })
    }

    pub(super) fn read(&self, key: Key) -> Record<'_> { Record::new(&self.as_slice()[key.range()]) }
}

impl Key {
    fn range(self) -> Range<usize> { self.start as usize..self.end as usize }
}
