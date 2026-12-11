use crate::error::{rejected, require};
use cosmos_foundation::Result;
use cosmos_intersection::RationalInputLimbs;
use cosmos_numeric::IntegerSign;

/// 借自完整载荷的精确标量数值。底域记录为 0～2 个指定正根，外根取非负根。
/// 四个系数表依次为有理部分、外根系数、外根内值和真值严格正的分母。
#[derive(Clone, Copy)]
pub(crate) struct ValueRef<'a> {
    roots: usize,
    values: &'a [u32],
}

impl<'a> ValueRef<'a> {
    pub(in crate::algebraic::general) fn raw_words(self) -> &'a [u32] {self.values}
    pub(in crate::algebraic::general) fn new(values: &'a [u32]) -> Result<Self> {
        let (&roots, values) = values.split_first().ok_or_else(rejected)?;
        require(roots <= 2)?;
        Ok(Self { roots: roots as usize, values })
    }

    pub(crate) fn root_count(self) -> usize { self.roots }

    pub(in crate::algebraic::general) fn same_slice(self,other:Self) -> bool {
        self.roots==other.roots && (core::ptr::eq(self.values,other.values)
            || (self.values.len()<=128 && self.values==other.values))
    }

    pub(in crate::algebraic::general) fn check_base(self) -> Result<()> {
        self.verify_layout()?;
        let width=1<<self.roots;
        for mask in 0..width {
            for part in [1,2] {require(matches!(self.coefficient(part,mask)?.sign,IntegerSign::Zero))?;}
            let d=self.coefficient(3,mask)?;
            require(if mask==0 {
                matches!(d.sign,IntegerSign::Positive)&&d.numerator==[1]&&d.denominator==[1]
            } else {matches!(d.sign,IntegerSign::Zero)})?;
        }
        Ok(())
    }

    pub(crate) fn root(self, axis: usize) -> Result<RationalInputLimbs<'a>> {
        require(axis < self.roots)?;
        self.rational_at(axis)
    }

    pub(crate) fn coefficient(self, part: usize, mask: usize) -> Result<RationalInputLimbs<'a>> {
        let width = 1 << self.roots;
        require(part < 4 && mask < width)?;
        self.rational_at(self.roots + part * width + mask)
    }

    pub(crate) fn verify_layout(self) -> Result<()> {
        let mut remainder = self.values;
        for _ in 0..(self.roots + 4 * (1 << self.roots)) {
            take_rational(&mut remainder)?;
        }
        require(remainder.is_empty())
    }

    pub(in crate::algebraic::general) fn exact_record(self, other: Self, cancel: cosmos_foundation::CancellationToken<'_>) -> Result<()> {
        require(self.roots == other.roots && self.values.len() == other.values.len())?;
        for (a,b) in self.values.chunks(256).zip(other.values.chunks(256)) {
            crate::error::observe(cancel)?;
            require(a==b)?;
        }
        Ok(())
    }

    fn rational_at(self, index: usize) -> Result<RationalInputLimbs<'a>> {
        let mut remainder = self.values;
        for _ in 0..index { take_rational(&mut remainder)?; }
        take_rational(&mut remainder)
    }
}

fn take_rational<'a>(remainder: &mut &'a [u32]) -> Result<RationalInputLimbs<'a>> {
    let [sign, n, d, values @ ..] = remainder else { return Err(rejected()); };
    let sign = match sign {
        0 => IntegerSign::Zero,
        1 => IntegerSign::Positive,
        2 => IntegerSign::Negative,
        _ => return Err(rejected()),
    };
    let (numerator, tail) = values.split_at_checked(*n as usize).ok_or_else(rejected)?;
    let (denominator, tail) = tail.split_at_checked(*d as usize).ok_or_else(rejected)?;
    *remainder = tail;
    Ok(RationalInputLimbs { sign, numerator, denominator })
}
