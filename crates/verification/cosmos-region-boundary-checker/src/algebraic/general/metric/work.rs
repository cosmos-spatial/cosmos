//! 受同账控制的可复用前缀。截断立即使尾部索引失效，容量仍由本对象登记。
use super::super::buffer::Buffer;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::ResourceLedger;

pub(super) struct Work<'l, T> {
    cells: Buffer<'l, T>,
    len: usize,
}

impl<'l, T: Copy> Work<'l, T> {
    pub(super) fn new(ledger: &'l ResourceLedger) -> Result<Self> {
        Ok(Self { cells: Buffer::new(ledger, 0)?, len: 0 })
    }

    pub(super) fn len(&self) -> usize { self.len }

    pub(super) fn slice(&self) -> &[T] { &self.cells.as_slice()[..self.len] }

    pub(super) fn slice_mut(&mut self) -> &mut [T] { &mut self.cells.as_mut_slice()[..self.len] }

    pub(super) fn trim(&mut self, len: usize) {
        assert!(len <= self.len);
        self.len = len;
    }

    pub(super) fn push(&mut self, value: T, cancel: CancellationToken<'_>) -> Result<usize> {
        let at = self.len;
        if let Some(slot) = self.cells.as_mut_slice().get_mut(at) { *slot = value; }
        else { self.cells.push(value, cancel)?; }
        self.len += 1;
        Ok(at)
    }

    pub(super) fn extend(&mut self, values: &[T], cancel: CancellationToken<'_>) -> Result<()> {
        for chunk in values.chunks(256) {
            crate::error::observe(cancel)?;
            for &value in chunk { self.push(value, cancel)?; }
        }
        Ok(())
    }

    pub(super) fn pop(&mut self) -> Option<T> {
        let value = self.slice().last().copied()?;
        self.len -= 1;
        Some(value)
    }
}
