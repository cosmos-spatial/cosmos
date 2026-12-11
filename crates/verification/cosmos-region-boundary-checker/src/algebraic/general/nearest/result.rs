use super::{Numbers, Pair};
use crate::{algebraic::general::{evaluate::Evaluator, view::AlgebraicScalarView}, error::{capacity_error, observe, rejected}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::RationalInputLimbs;
use cosmos_memory::{BufferLayout, SharedBuffer};
use cosmos_numeric::IntegerSign;
use cosmos_runtime::{BudgetedBuffer, PreparedResult, ResourceLedger};
use core::{cmp::Ordering, mem::size_of};

/// 一组自持的有序最近点及其精确平方距离。所有视图只借用本结果。
pub struct PublishedNearestPoints(pub(super) SharedBuffer<u32>);

impl PublishedNearestPoints {
    pub fn allocation_bytes(&self) -> u64 { self.0.allocation_bytes() }

    /// 精确平方距离，单位为平方纳米。距离取此值的非负平方根。
    pub fn squared_distance(&self) -> AlgebraicScalarView<'_> { self.value(0) }

    /// 精确纳米长度，保留其平方距离的非负根。
    pub fn distance_nm(&self) -> DistanceNm<'_> { DistanceNm(self) }

    /// 左操作数上的横、纵坐标，单位为纳米。
    pub fn left(&self) -> [AlgebraicScalarView<'_>; 2] { [self.value(1), self.value(2)] }

    /// 右操作数上的横、纵坐标，单位为纳米。
    pub fn right(&self) -> [AlgebraicScalarView<'_>; 2] { [self.value(3), self.value(4)] }

    fn value(&self, index: usize) -> AlgebraicScalarView<'_> {
        read(self.0.as_slice(), index).expect("已核最近点对载荷")
    }
}

/// 精确非负纳米长度。借用自持点对结果，保留任意合法平方距的实际根。
#[derive(Clone, Copy)]
pub struct DistanceNm<'a>(&'a PublishedNearestPoints);

impl DistanceNm<'_> {
    /// 与整纳米阈值比较。返回实际距离相对于阈值的次序，保留精确等号。
    pub fn compare_integer_nm(self, threshold: u64) -> Result<Ordering> {
        self.compare_integer_nm_with_cancel(threshold, CancellationToken::empty())
    }

    /// 可取消的比较，按非负数平方的严格单调性在精确数值域完成。
    pub fn compare_integer_nm_with_cancel(self, threshold: u64, cancel: CancellationToken<'_>) -> Result<Ordering> {
        self.compare_integer_nm_with_outer_control(threshold, cancel, 0)
    }

    /// 受控比较计入上层仍活工作集，返回普通报告的精确等号与次序。
    pub fn compare_integer_nm_with_outer_control(
        self, threshold: u64, cancel: CancellationToken<'_>, outer: u64,
    ) -> Result<Ordering> {
        self.compare_shifted(threshold, 0, cancel, 0, outer)
    }

    /// 额外偏置量最多是两个 u32 半径之和。平方最多 129 位，由五个 32 位字保存。
    pub(super) fn compare_shifted(
        self, threshold: u64, shift: u64, cancel: CancellationToken<'_>, other_borrowed: u64, outer: u64,
    ) -> Result<Ordering> {
        observe(cancel)?;
        let borrowed = self.0.0.allocation_bytes().checked_add(size_of::<PublishedNearestPoints>() as u64)
            .and_then(|n| n.checked_add(other_borrowed))
            .ok_or_else(capacity_error)?;
        let fixed = super::super::controls()?.checked_add(size_of::<(Self, CancellationToken<'_>, [u64; 4], [u32; 5])>() as u64)
            .and_then(|n| n.checked_add(outer))
            .ok_or_else(capacity_error)?;
        let limit = super::super::WORKING_SET_LIMIT;
        let ledger = ResourceLedger::new(borrowed, fixed, limit, limit)?;
        let result = self.compare_in(u128::from(threshold) + u128::from(shift), &ledger, cancel);
        ledger.seal()?;
        let order = result?;
        observe(cancel)?;
        Ok(order)
    }

    fn compare_in(self, threshold: u128, ledger: &ResourceLedger, cancel: CancellationToken<'_>) -> Result<Ordering> {
        let low = u128::from(threshold as u64);
        let high = threshold >> 64;
        let squared = low * low;
        let carry = (squared >> 64) + 2 * high * low;
        let top = (carry >> 64) + high * high;
        let limbs = [squared as u32, (squared >> 32) as u32, carry as u32, (carry >> 32) as u32, top as u32];
        let length = limbs.iter().rposition(|&word| word != 0).map_or(0, |i| i + 1);
        let sign = if length == 0 { IntegerSign::Zero } else { IntegerSign::Positive };
        let mut values = Numbers::new(ledger)?;
        let threshold = values.append_rational(RationalInputLimbs { sign, numerator: &limbs[..length], denominator: &[1] }, cancel)?;
        let mut eval = Evaluator::new(ledger, cancel);
        eval.compare_views(self.0.squared_distance().0, values.get(threshold)?)
    }
}

fn read(words: &[u32], index: usize) -> Result<AlgebraicScalarView<'_>> {
    let (offsets, words) = words.split_at_checked(5).ok_or_else(rejected)?;
    Numbers::from_words(words, offsets[index] as usize).map(AlgebraicScalarView)
}

pub(super) fn prepare<'l>(
    best: &Numbers<'_>, pair: Pair, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<PreparedResult<'l, u32>> {
    let [[x, y], [u, v]] = pair.points;
    let values = [pair.squared, x, y, u, v];
    let words = best.words();
    let length = words.len().checked_add(5).ok_or_else(crate::error::capacity_error)?;
    let mut candidate = BudgetedBuffer::try_allocate(ledger, BufferLayout::for_capacity(length as u64)?)?;
    let mut loan = candidate.loan();
    for value in values { loan.append(value.position())?; }
    for chunk in words.chunks(256) {
        observe(cancel)?;
        for &word in chunk { loan.append(word)?; }
    }
    let frozen = candidate.freeze(length).map_err(|(error, _)| error)?;
    for (index, value) in values.into_iter().enumerate() {
        let decoded = read(frozen.as_slice(), index)?.0;
        decoded.verify_layout()?;
        decoded.exact_record(best.get(value)?, cancel)?;
    }
    frozen.try_prepare_shared().map_err(|(error, _)| error)
}
