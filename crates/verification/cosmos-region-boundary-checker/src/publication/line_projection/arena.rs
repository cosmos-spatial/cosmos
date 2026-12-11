use super::{narrow, scalar::{Numbers, Value}};
use super::super::{encode::Writer, numbers::Record};
use crate::error::{capacity_error, observe, rejected};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::RationalInputLimbs;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::cmp::Ordering;

#[derive(Clone, Copy)]
pub(super) struct Key {
    start: u32,
    end: u32,
    pub(super) bounds: [i32; 2],
}

#[derive(Clone, Copy)]
pub(super) struct Range(pub(super) [Key; 2]);

/// 定容受控缓冲的摊销增长。只有当前缓冲持有各精确值，偏移在增长时保持。
/// 换手期间新旧缓冲同时计费。每次写入只保存实际分量字数。
pub(super) struct Arena<'l> {
    words: BudgetedScratch<'l, u32>,
    used: usize,
    ledger: &'l ResourceLedger,
}

impl<'l> Arena<'l> {
    pub(super) fn new(ledger: &'l ResourceLedger, edges: usize, cancel: CancellationToken<'_>) -> Result<Self> {
        let estimate = edges.checked_mul(18).ok_or_else(capacity_error)?;
        let words = BudgetedScratch::try_allocate_filled(ledger, estimate, 0, cancel)?;
        Ok(Self { words, used: 0, ledger })
    }

    pub(super) fn push(&mut self, [a, b]: [Value<'_>; 2], cancel: CancellationToken<'_>) -> Result<Range> {
        let mut measure = Writer::new(None, self.used, cancel);
        write_value(&mut measure, a)?;
        let (_, middle) = measure.finish()?;
        let mut measure = Writer::new(None, middle, cancel);
        write_value(&mut measure, b)?;
        let (_, end) = measure.finish()?;
        if end > self.words.as_slice().len() {
            let cap = end.max(self.words.as_slice().len().saturating_mul(2)).min(u32::MAX as usize);
            let mut grow = BudgetedScratch::try_allocate_filled(self.ledger, cap, 0, cancel)?;
            for (a, b) in grow.as_mut_slice()[..self.used].chunks_mut(256).zip(self.words.as_slice()[..self.used].chunks(256)) {
                observe(cancel)?;
                a.copy_from_slice(b);
            }
            self.words = grow;
        }
        let mut writer = Writer::new(Some(self.words.as_mut_slice()), self.used, cancel);
        write_value(&mut writer, a)?;
        write_value(&mut writer, b)?;
        let (_, written) = writer.finish()?;
        if written != end { return Err(rejected()); }
        let range = Range([
            Key { start: self.used as u32, end: middle as u32, bounds: narrow::cached_bounds(a) },
            Key { start: middle as u32, end: end as u32, bounds: narrow::cached_bounds(b) },
        ]);
        self.used = end;
        Ok(range)
    }

    pub(super) fn get(&self, key: Key) -> Result<Value<'_>> {
        let mut row = Record::new(self.words.as_slice().get(key.start as usize..key.end as usize).ok_or_else(rejected)?);
        let value = row.coordinate()?.into();
        row.finish()?;
        Ok(value)
    }

    pub(super) fn cmp(&self, a: Key, b: Key, numbers: &mut Numbers<'_, '_>) -> Result<Ordering> {
        observe(numbers.cancel)?;
        if let Some(order) = narrow::compare_cached(a.bounds, b.bounds) { return Ok(order); }
        numbers.cmp(self.get(a)?, self.get(b)?)
    }
}

pub(in crate::publication) fn write_value(writer: &mut Writer<'_, '_>, value: Value<'_>) -> Result<()> {
    use cosmos_numeric::QuadraticBranch::{Negative, Positive};
    writer.word(match value.radical { None => 0, Some((Negative, _)) => 1, Some((Positive, _)) => 2 })?;
    write_rational(writer, value.center)?;
    if let Some((_, root)) = value.radical { write_rational(writer, root)?; }
    Ok(())
}

pub(super) fn write_rational(writer: &mut Writer<'_, '_>, value: RationalInputLimbs<'_>) -> Result<()> {
    writer.raw_rational(value.sign, value.numerator, value.denominator)
}
