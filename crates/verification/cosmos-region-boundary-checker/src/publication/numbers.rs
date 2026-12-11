use crate::error::{rejected, require};
use cosmos_foundation::Result;
use cosmos_intersection::{QuadraticInputLimbs, RationalInputLimbs};
use cosmos_numeric::{IntegerSign, QuadraticBranch};

/// 发布区域中的规范有理数。来自受检封存结果，幅值按小端 32 位字组织。
#[derive(Clone, Copy)]
pub struct RegionRational<'a> {
    sign: IntegerSign,
    numerator: &'a [u32],
    denominator: &'a [u32],
}

impl<'a> RegionRational<'a> {
    pub fn sign(self) -> IntegerSign { self.sign }
    pub fn numerator_limbs(self) -> &'a [u32] { self.numerator }
    pub fn denominator_limbs(self) -> &'a [u32] { self.denominator }
}

impl<'a> From<RegionRational<'a>> for RationalInputLimbs<'a> {
    fn from(value: RegionRational<'a>) -> Self {
        Self { sign: value.sign, numerator: value.numerator, denominator: value.denominator }
    }
}

/// 精确坐标 a 或 a±√b，保留有理部分以及适用的分支与根内数。
#[derive(Clone, Copy)]
pub struct RegionCoordinate<'a> {
    center: RegionRational<'a>,
    radical: Option<(QuadraticBranch, RegionRational<'a>)>,
}

impl<'a> RegionCoordinate<'a> {
    pub fn center(self) -> RegionRational<'a> { self.center }
    pub fn radical(self) -> Option<(QuadraticBranch, RegionRational<'a>)> { self.radical }
}

impl<'a> From<RegionCoordinate<'a>> for QuadraticInputLimbs<'a> {
    fn from(value: RegionCoordinate<'a>) -> Self {
        Self { center: value.center.into(), radical: value.radical.map(|(branch, b)| (branch, b.into())) }
    }
}

/// 稳定点的精确横、纵坐标。
#[derive(Clone, Copy)]
pub struct RegionPoint<'a>(pub [RegionCoordinate<'a>; 2]);

/// 冻结记录的私有定界解码。数值合同由 Checker 对照已检来源后建立。
pub(super) struct Record<'a>(&'a [u32]);

impl<'a> Record<'a> {
    pub fn new(words: &'a [u32]) -> Self { Self(words) }

    pub(super) fn len(&self) -> usize { self.0.len() }

    pub(super) fn remaining(self) -> &'a [u32] { self.0 }

    pub fn take(&mut self, count: usize) -> Result<&'a [u32]> {
        let (head, tail) = self.0.split_at_checked(count).ok_or_else(rejected)?;
        self.0 = tail;
        Ok(head)
    }

    pub fn word(&mut self) -> Result<usize> { Ok(self.take(1)?[0] as usize) }

    pub fn finish(self) -> Result<()> { require(self.0.is_empty()) }

    /// 越过冻结的有理数记录，只读取定界字段。用于只判精确点表示域的入口扫描。
    pub fn skip_rational(&mut self) -> Result<()> {
        self.take(1)?;
        let n = self.word()?;
        let d = self.word()?;
        self.take(n.checked_add(d).ok_or_else(rejected)?)?;
        Ok(())
    }

    pub fn rational(&mut self) -> Result<RegionRational<'a>> {
        let sign = match self.word()? {
            0 => IntegerSign::Zero,
            1 => IntegerSign::Positive,
            2 => IntegerSign::Negative,
            _ => return Err(rejected()),
        };
        let n = self.word()?;
        let d = self.word()?;
        Ok(RegionRational { sign, numerator: self.take(n)?, denominator: self.take(d)? })
    }

    pub(super) fn coordinate(&mut self) -> Result<RegionCoordinate<'a>> {
        let kind = self.word()?;
        let center = self.rational()?;
        let radical = match kind {
            0 => None,
            1 => Some((QuadraticBranch::Negative, self.rational()?)),
            2 => Some((QuadraticBranch::Positive, self.rational()?)),
            _ => return Err(rejected()),
        };
        Ok(RegionCoordinate { center, radical })
    }

    pub fn point(&mut self) -> Result<RegionPoint<'a>> {
        Ok(RegionPoint([self.coordinate()?, self.coordinate()?]))
    }
}
