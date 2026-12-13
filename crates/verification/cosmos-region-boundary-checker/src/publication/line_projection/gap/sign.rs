//! 将纳米限值换为参数差的平方界。生产比较三根式，核验比较展开后的双根式。
use super::super::{PublishedLineProjection as Projection, scalar::{Numbers, Value}};
use crate::error::{capacity_error, require};
use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{
    FieldArithmetic, FieldStorage, IntegerSign::{Negative, Positive, Zero}, NaturalCapacity,
    QuadraticBranch, RationalRef, field_integer, multiradical_sign,
};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

pub(super) struct Scratch<'l> {
    words: BudgetedScratch<'l, u32>,
    small: usize,
    wide: usize,
}

pub(super) struct Limit<'a> {
    h: RationalRef<'a, 'a>,
    coefficients: FieldStorage<'a, 10>,
    sign: FieldStorage<'a, 13>,
}

impl<'l> Scratch<'l> {
    /// K 覆盖方向、端点及整纳米限值。直接系数及 H 在 32(K+1) 位以内。
    /// 令 B 是中心差、两根内数及 H 的分母之积，B < 2^(10K+2)。
    /// 若系数分母整除 B^e、绝对值小于 2^m，消去 w 根中的一个后
    /// e' = 2e+w，m' = 2m+w(6K+2)+w。三层从 (1,6K+2) 到 (25,25(6K+2)+17)。
    /// 按两份规范分量的四则许可再加两位，840(K+1) 覆盖部分和及临时乘积。
    pub(super) fn new(bits: u64, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>) -> Result<Self> {
        let unit = bits.checked_add(1).ok_or_else(capacity_error)?;
        let width = |factor| -> Result<usize> {
            Ok(NaturalCapacity::for_max_bits(unit.checked_mul(factor).ok_or_else(capacity_error)?)?.limb_capacity())
        };
        let small = width(32)?;
        let wide = width(840)?;
        let head = FieldStorage::<5>::words([small; 5], small)?;
        let coeff = FieldStorage::<10>::words([small; 10], small)?;
        let sign = FieldStorage::<13>::words([wide; 13], wide)?;
        let count = head.checked_add(coeff).and_then(|n| n.checked_add(sign)).ok_or_else(capacity_error)?;
        let words = BudgetedScratch::try_allocate_filled(ledger, count, 0, cancel)?;
        Ok(Self { words, small, wide })
    }

    /// 非零限值与非零方向保证 H 严格为正。坐标原点在同帧差中相消。
    pub(super) fn limit(
        &mut self, image: &Projection, nm: u64, numbers: &mut Numbers<'_, '_>,
    ) -> Result<Limit<'_>> {
        let [x, y] = image.frame()?.direction;
        let x = numbers.rational(x.into())?;
        let y = numbers.rational(y.into())?;
        let cancel = numbers.cancel;
        let small = self.small;
        let (head, rest) = self.words.as_mut_slice().split_at_mut(FieldStorage::<5>::words([small; 5], small)?);
        let (coeff, sign) = rest.split_at_mut(FieldStorage::<10>::words([small; 10], small)?);
        let FieldStorage { slots: [xx, yy, norm, square, result], mut arithmetic } =
            FieldStorage::from_buffer(head, [small; 5], small)?;
        let mut ops = FieldArithmetic { workspace: &mut arithmetic, cancel };
        let x2 = ops.mul(&x, &x, xx)?;
        let y2 = ops.mul(&y, &y, yy)?;
        let norm = ops.add(&x2, &y2, norm)?;
        let words = [nm as u32, (nm >> 32) as u32];
        let limit = field_integer(Positive, &words[..1 + usize::from(words[1] != 0)], cancel)?;
        let square = ops.mul(&limit, &limit, square)?;
        let h = ops.div(&square, &norm, result)?;
        require(matches!(h.numerator().sign(), Positive))?;
        Ok(Limit {
            h, coefficients: FieldStorage::from_buffer(coeff, [small; 10], small)?,
            sign: FieldStorage::from_buffer(sign, [self.wide; 13], self.wide)?,
        })
    }
}

impl Limit<'_> {
    /// 对已严格分离的一对比较右起点减左终点与 √H。缺根用 0·√1 表示。
    pub(super) fn direct(
        &mut self, left: Value<'_>, right: Value<'_>, numbers: &mut Numbers<'_, '_>,
    ) -> Result<Ordering> {
        let a = numbers.scalar(left)?;
        let b = numbers.scalar(right)?;
        let cancel = numbers.cancel;
        let zero = field_integer(Zero, &[], cancel)?;
        let one = field_integer(Positive, &[1], cancel)?;
        let neg = field_integer(Negative, &[1], cancel)?;
        let mut ops = FieldArithmetic { workspace: &mut self.coefficients.arithmetic, cancel };
        let c = ops.sub(&b.center, &a.center, self.coefficients.slots[0].reborrow())?;
        let (s, u) = match &b.radical {
            Some((QuadraticBranch::Positive, root)) => (&one, root),
            Some((QuadraticBranch::Negative, root)) => (&neg, root),
            None => (&zero, &one),
        };
        let (t, v) = match &a.radical {
            Some((QuadraticBranch::Positive, root)) => (&neg, root),
            Some((QuadraticBranch::Negative, root)) => (&one, root),
            None => (&zero, &one),
        };
        multiradical_sign(&[u, v, &self.h], &[&c, s, t, &zero, &neg, &zero, &zero, &zero], &mut self.sign, cancel)
    }

    /// 反向按左终点减右起点展开平方。已证两区间严格分离，故平方与原距离同序。
    /// (c+s√u+t√v)²−H 的四个掩码系数分别对应 1、√u、√v、√(uv)。
    pub(super) fn squared(
        &mut self, left: Value<'_>, right: Value<'_>, numbers: &mut Numbers<'_, '_>,
    ) -> Result<Ordering> {
        let a = numbers.scalar(left)?;
        let b = numbers.scalar(right)?;
        let cancel = numbers.cancel;
        let zero = field_integer(Zero, &[], cancel)?;
        let one = field_integer(Positive, &[1], cancel)?;
        let two = field_integer(Positive, &[2], cancel)?;
        let mut ops = FieldArithmetic { workspace: &mut self.coefficients.arithmetic, cancel };
        let [diff, product, x, y, constant, double, spare, p, q, z] =
            self.coefficients.slots.each_mut().map(|slot| slot.reborrow());
        let c = ops.sub(&a.center, &b.center, diff)?;
        let c2 = ops.mul(&c, &c, product)?;
        let u = a.radical.as_ref().map(|(_, r)| r);
        let v = b.radical.as_ref().map(|(_, r)| r);
        let first = ops.add(&c2, u.unwrap_or(&zero), x)?;
        let second = ops.add(&first, v.unwrap_or(&zero), y)?;
        let base = ops.sub(&second, &self.h, constant)?;
        let twice = ops.mul(&c, &two, double)?;
        let neg = one.negated(cancel)?;
        let s = match &a.radical {
            Some((QuadraticBranch::Negative, _)) => &neg,
            Some(_) => &one, None => &zero,
        };
        let t = match &b.radical {
            Some((QuadraticBranch::Positive, _)) => &neg,
            Some(_) => &one, None => &zero,
        };
        let st = ops.mul(s, t, spare)?;
        let cross = ops.mul(&two, &st, z)?;
        let left = ops.mul(&twice, s, p)?;
        let right = ops.mul(&twice, t, q)?;
        multiradical_sign(&[u.unwrap_or(&one), v.unwrap_or(&one)], &[&base, &left, &right, &cross], &mut self.sign, cancel)
    }
}
