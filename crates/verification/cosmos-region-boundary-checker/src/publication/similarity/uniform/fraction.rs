use crate::{error::require, publication::encode::Writer};
use cosmos_foundation::Result;
use cosmos_intersection::RationalInputLimbs;
use cosmos_numeric::IntegerSign;

/// 完整 u128 幅值，符号单独保存。保持与既有小端有理编码的无损交换。
#[derive(Clone, Copy)]
pub(super) struct Fraction {
    pub(super) sign: IntegerSign,
    numerator: u128,
    denominator: u128,
}

impl Fraction {
    /// 只解码四字内的结构与零规范。非零输入的既约性由相应调用点核对。
    pub(super) fn decode(value: RationalInputLimbs<'_>) -> Result<Option<Self>> {
        let [n, d] = [value.numerator, value.denominator];
        if n.len() > 4 || d.len() > 4 { return Ok(None); }
        require(n.last() != Some(&0) && d.last().is_some_and(|&top| top != 0))?;
        let numerator = magnitude(n);
        let denominator = magnitude(d);
        require(if matches!(value.sign, IntegerSign::Zero) {
            n.is_empty() && denominator == 1
        } else {
            !n.is_empty()
        })?;
        Ok(Some(Self { sign: value.sign, numerator, denominator }))
    }

    pub(super) fn reduced(self) -> bool {
        gcd(self.numerator, self.denominator) == 1
    }

    pub(super) fn bits(self) -> u64 {
        u64::from(u128::BITS - self.numerator.max(self.denominator).leading_zeros())
    }

    /// @brief 先交叉约分再乘。两输入各自既约时，余下两积互素。
    /// @return 完整窄幅值或 None，后者转交多字精确乘法。
    pub(super) fn multiply(self, factor: Self) -> Option<Self> {
        if matches!(self.sign, IntegerSign::Zero) { return Some(self); }
        let x = gcd(self.numerator, factor.denominator);
        let y = gcd(factor.numerator, self.denominator);
        Some(Self {
            sign: self.sign,
            numerator: (self.numerator / x).checked_mul(factor.numerator / y)?,
            denominator: (self.denominator / y).checked_mul(factor.denominator / x)?,
        })
    }

    /// @brief 对实际冻结的结果独立核对标量比。只允许规范目标。
    /// @pre 源规范，倍率严格为正。约分在源、目标之间进行。
    /// @note 两个既约非零数取商时，公共分子因子与公共分母因子移除后，
    /// 商的剩余对角乘积互素。若其超过窄幅域，商不可能等于已证窄倍率。
    pub(super) fn check_quotient(self, source: Self, factor: Self) -> Result<()> {
        require(self.reduced() && core::mem::discriminant(&self.sign) == core::mem::discriminant(&source.sign))?;
        if matches!(source.sign, IntegerSign::Zero) { return Ok(()); }
        let n = gcd(self.numerator, source.numerator);
        let d = gcd(self.denominator, source.denominator);
        require((self.numerator / n).checked_mul(source.denominator / d) == Some(factor.numerator)
            && (source.numerator / n).checked_mul(self.denominator / d) == Some(factor.denominator))
    }

    pub(super) fn words(self) -> FractionWords {
        let split = |magnitude: u128| core::array::from_fn(|i| (magnitude >> (i * 32)) as u32);
        let len = |n: u128| (u128::BITS - n.leading_zeros()).div_ceil(32) as usize;
        FractionWords {
            sign: self.sign, numerator: split(self.numerator), denominator: split(self.denominator),
            length: [len(self.numerator), len(self.denominator)],
        }
    }

    pub(super) fn write(self, out: &mut Writer<'_, '_>) -> Result<()> {
        let words = self.words();
        let input = words.input();
        out.raw_rational(input.sign, input.numerator, input.denominator)
    }
}

pub(super) struct FractionWords {
    sign: IntegerSign,
    numerator: [u32; 4],
    denominator: [u32; 4],
    length: [usize; 2],
}

impl FractionWords {
    pub(super) fn input(&self) -> RationalInputLimbs<'_> {
        RationalInputLimbs {
            sign: self.sign,
            numerator: &self.numerator[..self.length[0]],
            denominator: &self.denominator[..self.length[1]],
        }
    }
}

fn magnitude(words: &[u32]) -> u128 {
    words.iter().rev().fold(0, |acc, &word| (acc << 32) | u128::from(word))
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    if a == 1 || b == 1 { return 1; }
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}
