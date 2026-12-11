use super::slots::{MISSING, add, filled};
use crate::error::{observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

#[derive(Clone, Copy)]
pub(super) struct Origin { pub(super) side: usize, pub(super) id: usize }

/// 参与输出的原编号只有一个稳定号。未选中目录项没有反向引用。
pub(super) struct Order<'l> {
    pub(super) origins: BudgetedScratch<'l, Origin>,
    inverse: BudgetedScratch<'l, usize>,
    lengths: [usize; 2],
}

impl<'l> Order<'l> {
    pub(super) fn build(
        origins: BudgetedScratch<'l, Origin>, lengths: [usize; 2], count: usize,
        ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        require(origins.as_slice().len() == count)?;
        let total = add(lengths[0], lengths[1])?;
        let mut inverse = filled(ledger, total, MISSING, cancel)?;
        for (stable, &origin) in origins.as_slice().iter().enumerate() {
            observe(cancel)?;
            let slot = location(lengths, origin)?;
            require(inverse.as_slice()[slot] == MISSING)?;
            inverse.as_mut_slice()[slot] = stable;
        }
        Ok(Self { origins, inverse, lengths })
    }

    pub(super) fn stable(&self, side: usize, id: usize) -> Result<usize> {
        let rank = self.inverse.as_slice()[location(self.lengths, Origin { side, id })?];
        require(rank != MISSING)?;
        Ok(rank)
    }
}

fn location(lengths: [usize; 2], Origin { side, id }: Origin) -> Result<usize> {
    require(id < *lengths.get(side).ok_or_else(rejected)?)?;
    if side == 0 { Ok(id) } else { add(lengths[0], id) }
}
