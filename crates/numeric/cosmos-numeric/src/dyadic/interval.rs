use cosmos_foundation::Result;
use core::cmp::Ordering::{Equal, Greater, Less};

use crate::IntegerSign;
use super::{DyadicContext, context::{capacity, invariant}, integer::Value};

/// 同一精度的闭区间。两个界均是有符号整数乘 2^-fraction_bits。
/// 结果存储由建立时的账目持有，消费完成后随值归还。
pub struct DyadicInterval<'l> {
    pub(super) lo: Value<'l>,
    pub(super) hi: Value<'l>,
    pub(super) bits: u64,
}

impl DyadicInterval<'_> {
    pub fn lower(&self) -> (IntegerSign, &[u32]) { (self.lo.sign(), self.lo.limbs()) }
    pub fn upper(&self) -> (IntegerSign, &[u32]) { (self.hi.sign(), self.hi.limbs()) }
}

impl<'l> DyadicContext<'l, '_> {
    pub(super) fn range(&self, lo: Value<'l>, hi: Value<'l>) -> DyadicInterval<'l> {
        DyadicInterval { lo, hi, bits: self.bits }
    }

    fn check(&self, x: &DyadicInterval<'_>) -> Result<()> {
        self.observe()?;
        if x.bits == self.bits { Ok(()) } else { Err(invariant()) }
    }

    pub fn zero(&self) -> DyadicInterval<'l> { self.range(Value::zero(), Value::zero()) }

    /// @brief 在本上下文的二进格上，按精确有符号整数恢复两个界，保留每个低位。
    /// @pre 两个整数分别为下界和上界乘 2^fraction_bits 后的值。幅值低字在前，非零无高零。
    /// @post 负零、符号矛盾、非规范幅值与逆序均失败。只借输入到复制完成，取消时无结果。
    /// @complexity n 个幅值字，时间与空间均为 O(n+1)，堆幅值按实际长度计入本轮账目。
    /// @thread_safety 同步复制，结果不持有输入或其他工作格的视图。
    pub fn from_grid_bounds(
        &self, lower: (IntegerSign, &[u32]), upper: (IntegerSign, &[u32]),
    ) -> Result<DyadicInterval<'l>> {
        self.observe()?;
        let read = |(sign, words): (IntegerSign, &[u32])| {
            if words.last() == Some(&0) || words.is_empty() != matches!(sign, IntegerSign::Zero) {
                return Err(invariant());
            }
            Value::from_limbs(words, matches!(sign, IntegerSign::Negative), self)
        };
        let (lo, hi) = (read(lower)?, read(upper)?);
        if lo.cmp(&hi, self)? == Greater { return Err(invariant()); }
        Ok(self.range(lo, hi))
    }

    /// 以向外舍入包围精确的规范分子/正分母。幅值低字在前。
    /// 算术工作区按实际自然数和工作精度准入，无共享可写状态。零幅值当且仅当符号为零。
    pub fn ratio(&self, sign: IntegerSign, n: &[u32], d: &[u32]) -> Result<DyadicInterval<'l>> {
        if n.is_empty() != matches!(sign, IntegerSign::Zero) || d.is_empty() { return Err(invariant()); }
        let (lo, inexact) = self.quotient(n, d, self.bits)?;
        self.from_floor(lo, inexact, matches!(sign, IntegerSign::Negative))
    }

    pub fn unsigned(&self, x: u64) -> Result<DyadicInterval<'l>> {
        let words = [x as u32, (x >> 32) as u32];
        let size = (64 - x.leading_zeros()).div_ceil(32) as usize;
        let sign = if size == 0 { IntegerSign::Zero } else { IntegerSign::Positive };
        self.ratio(sign, &words[..size], &[1])
    }

    /// 直接包围精确正有理的平方根，无中间输入舍入。整数完全平方走等价的精确转换。
    pub fn sqrt_ratio(&self, numerator: &[u32], denominator: &[u32]) -> Result<DyadicInterval<'l>> {
        self.observe()?;
        if denominator.is_empty() { return Err(invariant()); }
        if denominator == [1] && numerator.len() <= 2 && numerator.last() != Some(&0) {
            let x = numerator.iter().rev().fold(0u64, |acc, &word| (acc << 32) | u64::from(word));
            let root = x.isqrt();
            if root * root == x { return self.unsigned(root); }
        }
        let shift = self.bits.checked_mul(2).ok_or_else(capacity)?;
        let (lo, inexact) = self.root_ratio(numerator, denominator, shift)?;
        self.from_floor(lo, inexact, false)
    }

    fn from_floor(&self, lo: Value<'l>, inexact: bool, negative: bool) -> Result<DyadicInterval<'l>> {
        let hi = self.directed(lo.try_copy(self)?, inexact, negative, !negative)?;
        let lo = if negative { lo.opposite() } else { lo };
        Ok(if negative { self.range(hi, lo) } else { self.range(lo, hi) })
    }

    pub fn copy(&self, x: &DyadicInterval<'_>) -> Result<DyadicInterval<'l>> {
        self.check(x)?;
        Ok(self.range(x.lo.try_copy(self)?, x.hi.try_copy(self)?))
    }

    pub fn negate(&self, x: DyadicInterval<'l>) -> Result<DyadicInterval<'l>> {
        self.check(&x)?;
        Ok(self.range(x.hi.opposite(), x.lo.opposite()))
    }

    /// 精确相加两个同格区间，累加不引入新舍入。
    pub fn add(&self, a: &DyadicInterval<'l>, b: &DyadicInterval<'l>) -> Result<DyadicInterval<'l>> {
        self.check(a)?;
        self.check(b)?;
        Ok(self.range(a.lo.add(&b.lo, false, self)?, a.hi.add(&b.hi, false, self)?))
    }

    pub fn sub(&self, a: &DyadicInterval<'l>, b: &DyadicInterval<'l>) -> Result<DyadicInterval<'l>> {
        self.check(a)?;
        self.check(b)?;
        Ok(self.range(a.lo.add(&b.hi, true, self)?, a.hi.add(&b.lo, true, self)?))
    }

    pub fn half(&self, x: &DyadicInterval<'l>) -> Result<DyadicInterval<'l>> {
        self.check(x)?;
        Ok(self.range(self.downshift(&x.lo, 1, false)?, self.downshift(&x.hi, 1, true)?))
    }

    pub fn scale_unsigned(&self, x: &DyadicInterval<'l>, factor: u32) -> Result<DyadicInterval<'l>> {
        self.check(x)?;
        let k = if factor == 0 { Value::zero() } else { Value::from_limbs(&[factor], false, self)? };
        Ok(self.range(x.lo.mul_raw(&k, self)?, x.hi.mul_raw(&k, self)?))
    }

    /// 乘法先取四角的精确极值，再反向缩位，端点分别取 floor 与 ceil。
    pub fn mul(&self, a: &DyadicInterval<'l>, b: &DyadicInterval<'l>) -> Result<DyadicInterval<'l>> {
        self.check(a)?;
        self.check(b)?;
        if !a.lo.negative && !b.lo.negative {
            return self.rescale(a.lo.mul_raw(&b.lo, self)?, a.hi.mul_raw(&b.hi, self)?);
        }
        let mut lo = a.lo.mul_raw(&b.lo, self)?;
        let mut hi = lo.try_copy(self)?;
        for (x, y) in [(&a.lo, &b.hi), (&a.hi, &b.lo), (&a.hi, &b.hi)] {
            let product = x.mul_raw(y, self)?;
            if product.cmp(&lo, self)? == Less { lo = product; }
            else if product.cmp(&hi, self)? == Greater { hi = product; }
        }
        self.rescale(lo, hi)
    }

    fn rescale(&self, lo: Value<'l>, hi: Value<'l>) -> Result<DyadicInterval<'l>> {
        Ok(self.range(self.downshift(&lo, self.bits, false)?, self.downshift(&hi, self.bits, true)?))
    }

    pub fn abs(&self, x: DyadicInterval<'l>) -> Result<DyadicInterval<'l>> {
        self.check(&x)?;
        if !x.lo.negative { return Ok(x); }
        if x.hi.negative { return self.negate(x); }
        let left = x.lo.opposite();
        let hi = if left.cmp(&x.hi, self)? == Greater { left } else { x.hi };
        Ok(self.range(Value::zero(), hi))
    }

    pub fn square(&self, x: &DyadicInterval<'l>) -> Result<DyadicInterval<'l>> {
        let y = self.abs(self.copy(x)?)?;
        self.mul(&y, &y)
    }

    /// 单调平方根保序。调用者须保证区间下界非负。
    pub fn sqrt(&self, x: &DyadicInterval<'l>) -> Result<DyadicInterval<'l>> {
        self.check(x)?;
        if x.lo.negative { return Err(invariant()); }
        let (lo, _) = self.root_ratio(x.lo.limbs(), &[1], self.bits)?;
        let (hi, inexact) = self.root_ratio(x.hi.limbs(), &[1], self.bits)?;
        Ok(self.range(lo, self.directed(hi, inexact, false, true)?))
    }

    /// 包围 a/b。a 必须非负，b 的下界必须严格为正。
    pub fn div_positive(&self, a: &DyadicInterval<'l>, b: &DyadicInterval<'l>) -> Result<DyadicInterval<'l>> {
        self.check(a)?;
        self.check(b)?;
        if a.lo.negative || !matches!(b.lo.sign(), IntegerSign::Positive) { return Err(invariant()); }
        let (lo, _) = self.quotient(a.lo.limbs(), b.hi.limbs(), self.bits)?;
        let (hi, inexact) = self.quotient(a.hi.limbs(), b.lo.limbs(), self.bits)?;
        Ok(self.range(lo, self.directed(hi, inexact, false, true)?))
    }

    /// 当已从定义推出真值落在 [0, bound] 时，用同格的额外事实缩窄区间。
    /// bound 的上界用于交集。只在有该外部数学事实的具名算法内部使用。
    pub fn intersect_nonnegative(&self, x: DyadicInterval<'l>, bound: Option<&DyadicInterval<'l>>) -> Result<DyadicInterval<'l>> {
        self.check(&x)?;
        let lo = if x.lo.negative { Value::zero() } else { x.lo };
        let hi = if let Some(bound) = bound {
            self.check(bound)?;
            if bound.hi.cmp(&x.hi, self)? == Less { bound.hi.try_copy(self)? } else { x.hi }
        } else { x.hi };
        if lo.cmp(&hi, self)? == Greater { return Err(invariant()); }
        Ok(self.range(lo, hi))
    }

    pub fn hull(&self, a: DyadicInterval<'l>, b: DyadicInterval<'l>) -> Result<DyadicInterval<'l>> {
        self.check(&a)?;
        self.check(&b)?;
        let lo = if a.lo.cmp(&b.lo, self)? == Greater { b.lo } else { a.lo };
        let hi = if a.hi.cmp(&b.hi, self)? == Less { b.hi } else { a.hi };
        Ok(self.range(lo, hi))
    }

    /// 对端点的真实整数差做精确比较，接受宽度等于最大容许值。
    pub fn within_width(&self, x: &DyadicInterval<'l>, maximum_width_bits: u64) -> Result<bool> {
        self.check(x)?;
        let width = x.hi.add(&x.lo, true, self)?;
        if width.negative { return Err(invariant()); }
        let Some(exponent) = self.bits.checked_sub(maximum_width_bits) else { return Ok(width.used == 0); };
        Ok(matches!(width.cmp(&self.power_of_two(exponent)?, self)?, Less | Equal))
    }
}
