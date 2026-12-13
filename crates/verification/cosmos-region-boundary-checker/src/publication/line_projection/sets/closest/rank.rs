//! 受信的参数跨度比较。所有算术输入直接借自已核投影，未核输出不参与运算。
use super::super::super::scalar::{Numbers, Value};
use crate::error::{capacity_error, observe};
use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{
    FieldArithmetic, FieldStorage, IntegerSign::{Negative, Positive, Zero}, NaturalCapacity,
    QuadraticBranch, field_integer, four_radical_sign,
};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

pub(super) type Span<'a> = [Value<'a>; 2];

pub(super) struct Rank<'l> {
    words: BudgetedScratch<'l, u32>,
    small: usize,
    wide: usize,
}

impl<'l> Rank<'l> {
    /// K 是每个中心或根内数的最大分量位数，B 是八个分母之积，B<2^(8K)。
    /// 原系数分母整除 B，绝对值小于 2^M，M=K+3。消去 w 根中的一个后
    /// 分母指数和数值界从 (e,m) 变为 (2e+w,2m+wM+w)。四层得 (65,65M+49)。
    /// 每步四则按两个规范输入的位长和另加两位，1200(K+1) 足够。
    pub(super) fn new(bits: u64, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>) -> Result<Self> {
        let unit = bits.checked_add(1).ok_or_else(capacity_error)?;
        let width = |factor| -> Result<usize> {
            Ok(NaturalCapacity::for_max_bits(unit.checked_mul(factor).ok_or_else(capacity_error)?)?.limb_capacity())
        };
        let small = width(8)?;
        let wide = width(1200)?;
        let head = FieldStorage::<3>::words([small; 3], small)?;
        let sign = FieldStorage::<22>::words([wide; 22], wide)?;
        let count = head.checked_add(sign).ok_or_else(capacity_error)?;
        let words = BudgetedScratch::try_allocate_filled(ledger, count, 0, cancel)?;
        Ok(Self { words, small, wide })
    }

    /// 比较 b−a 与 d−c。常数项合并有理中心，非零根项各占独立掩码，
    /// 相关根及完全相消由实符号原语处理。方向的公共正比例因子无需开方。
    pub(super) fn compare(
        &mut self, [a, b]: Span<'_>, [c, d]: Span<'_>, numbers: &mut Numbers<'_, '_>,
    ) -> Result<Ordering> {
        let cancel = numbers.cancel;
        observe(cancel)?;
        let values = [numbers.scalar(b)?, numbers.scalar(a)?, numbers.scalar(c)?, numbers.scalar(d)?];
        let small = self.small;
        let count = FieldStorage::<3>::words([small; 3], small)?;
        let (head, rest) = self.words.as_mut_slice().split_at_mut(count);
        let FieldStorage { slots: [first, second, delta], mut arithmetic } =
            FieldStorage::from_buffer(head, [small; 3], small)?;
        let mut ops = FieldArithmetic { workspace: &mut arithmetic, cancel };
        let first = ops.sub(&values[0].center, &values[1].center, first)?;
        let second = ops.sub(&values[2].center, &values[3].center, second)?;
        let center = ops.add(&first, &second, delta)?;
        let zero = field_integer(Zero, &[], cancel)?;
        let one = field_integer(Positive, &[1], cancel)?;
        let neg = field_integer(Negative, &[1], cancel)?;
        let mut roots = [&one; 4];
        let mut coefficients = [&zero; 16];
        coefficients[0] = &center;
        let mut n = 0;
        for (i, value) in values.iter().enumerate() {
            if let Some((branch, root)) = &value.radical {
                let positive = matches!(branch, QuadraticBranch::Positive) == (i % 2 == 0);
                roots[n] = root;
                coefficients[1 << n] = if positive { &one } else { &neg };
                n += 1;
            }
        }
        let mut scratch = FieldStorage::from_buffer(rest, [self.wide; 22], self.wide)?;
        four_radical_sign(&roots[..n], &coefficients[..1 << n], &mut scratch, cancel)
    }
}
