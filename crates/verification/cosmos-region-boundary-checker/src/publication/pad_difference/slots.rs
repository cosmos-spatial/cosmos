use crate::error::{capacity_error, observe};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

pub(super) const MISSING: usize = usize::MAX;

pub(super) fn add(a: usize, b: usize) -> Result<usize> { a.checked_add(b).ok_or_else(capacity_error) }

pub(super) fn filled<'l, T: Copy>(
    ledger: &'l ResourceLedger, count: usize, value: T, cancel: CancellationToken<'_>,
) -> Result<BudgetedScratch<'l, T>> {
    let mut slots = BudgetedScratch::try_allocate(ledger, count)?;
    for _ in 0..count {
        observe(cancel)?;
        slots.push(value)?;
    }
    Ok(slots)
}
