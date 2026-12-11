//! 代数标量的紧凑数值记录与工作区转接。临时计算行号不能进入记录。

mod record;
mod interval;
mod write;

use super::buffer::Buffer;
use crate::error::{capacity_error, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{RationalInputLimbs, algebraic_pair::AlgebraicCoordinateFormula};
use cosmos_numeric::{RadicalWorkspace, RationalRef};
use cosmos_runtime::ResourceLedger;
use interval::Bounds;
pub(super) use record::ValueRef;

pub(super) fn frozen_bounds(value: ValueRef<'_>) -> Result<Option<[i64; 2]>> {
    Ok(interval::from_frozen(value)?.scaled())
}

/// 以共同分母 2^24 给旧域坐标作有证外包。容量不足只取消筛选资格。
pub(super) fn coordinate_bounds(value: cosmos_intersection::QuadraticInputLimbs<'_>) -> Option<[i64; 2]> {
    use cosmos_numeric::{IntegerSign, QuadraticBranch};
    match value.radical {
        None => interval::rational(value.center).scaled(),
        Some((branch, root)) => {
            let sign = if matches!(branch, QuadraticBranch::Positive) { IntegerSign::Positive } else { IntegerSign::Negative };
            let weight = RationalInputLimbs { sign, numerator: &[1], denominator: &[1] };
            interval::quadratic(root, [value.center, weight]).scaled()
        }
    }
}

/// 只在生成本次几何的数值区内有意义的短索引。公开读取不交付此索引。
#[derive(Clone, Copy)]
pub(super) struct Value(u32,Bounds);

pub(super) struct Numbers<'l> {
    words: Buffer<'l, u32>,
}

impl<'l> Numbers<'l> {
    /// 冻结值按完整记录复制，保持分式和外层实根分支。
    pub(super) fn import(&mut self,value:ValueRef<'_>,cancel:CancellationToken<'_>) -> Result<Value> {
        value.verify_layout()?;
        let start=self.words.push(0,cancel)?;
        self.words.push(value.root_count() as u32,cancel)?;
        self.words.extend(value.raw_words(),cancel)?;
        self.finish(start,interval::from_frozen(value)?)
    }

    /// 紧凑内缩两根式的底域分子已约到实际正有理分母。根按同点选定顺序且无相同项。
    pub(super) fn append_two_roots(
        &mut self,roots:[RationalInputLimbs<'_>;2],terms:[RationalInputLimbs<'_>;3],cancel:CancellationToken<'_>,
    ) -> Result<Value> {
        let start=self.words.push(0,cancel)?;
        self.words.push(2,cancel)?;
        for r in roots.into_iter().chain(terms) {write::append_rational(&mut self.words,r,cancel)?;}
        for _ in 0..9 {self.words.extend(&[0,0,1,1],cancel)?;}
        self.words.extend(&[1,1,1,1,1],cancel)?;
        for _ in 0..3 {self.words.extend(&[0,0,1,1],cancel)?;}
        let value=ValueRef::new(&self.words.as_slice()[start+1..])?;
        self.finish(start,interval::from_frozen(value)?)
    }
    pub(super) fn new(ledger: &'l ResourceLedger) -> Result<Self> {
        Ok(Self { words: Buffer::new(ledger, 0)? })
    }

    pub(super) fn words(&self) -> &[u32] { self.words.as_slice() }

    pub(super) fn extend_from(&mut self, source: &Numbers<'_>, cancel: CancellationToken<'_>) -> Result<u32> {
        let start = u32::try_from(self.words.len()).map_err(|_| capacity_error())?;
        let length = self.words.len().checked_add(source.words().len()).ok_or_else(capacity_error)?;
        u32::try_from(length).map_err(|_| capacity_error())?;
        self.words.extend(source.words(), cancel)?;
        Ok(start)
    }

    pub(super) fn get(&self, value: Value) -> Result<ValueRef<'_>> {
        Self::from_words(self.words(), value.0 as usize)
    }

    pub(super) fn copy(
        &mut self, source: &Numbers<'_>, value: Value, cancel: CancellationToken<'_>,
    ) -> Result<Value> {
        let tail = source.words().get(value.0 as usize..).ok_or_else(rejected)?;
        let n = (*tail.first().ok_or_else(rejected)? as usize).checked_add(1).ok_or_else(capacity_error)?;
        let start = u32::try_from(self.words.len()).map_err(|_| capacity_error())?;
        self.words.extend(tail.get(..n).ok_or_else(rejected)?,cancel)?;
        Ok(Value(start,value.1))
    }

    pub(super) fn from_words(words: &[u32], start: usize) -> Result<ValueRef<'_>> {
        let tail = words.get(start..).ok_or_else(rejected)?;
        let (&length, words) = tail.split_first().ok_or_else(rejected)?;
        ValueRef::new(words.get(..length as usize).ok_or_else(rejected)?)
    }

    /// @brief 追加显式数值记录。值不再借用算术临时区，根分支已由带符号系数确定。
    pub(super) fn append(
        &mut self,
        roots: &[&RationalRef<'_, '_>],
        work: &RadicalWorkspace<'_, '_, '_>,
        value: AlgebraicCoordinateFormula,
        cancel: CancellationToken<'_>,
    ) -> Result<Value> {
        let part = value.numerator;
        let rows = [part.constant, part.weight, part.radicand, value.denominator];
        let mut used = 0usize;
        for row in rows {
            for mask in 1..(1 << roots.len()) {
                if !matches!(work.coefficient(row, mask)?.numerator().sign(), cosmos_numeric::IntegerSign::Zero) {
                    used |= mask;
                }
            }
        }
        require(used.count_ones() <= 2)?;
        let start = self.words.push(0, cancel)?;
        self.words.push(used.count_ones(), cancel)?;
        for (axis, root) in roots.iter().enumerate() {
            if used & (1 << axis) != 0 { self.rational(root, cancel)?; }
        }
        for row in rows {
            for mask in 0..(1 << roots.len()) {
                if mask & !used == 0 { self.rational(&work.coefficient(row, mask)?, cancel)?; }
            }
        }
        let interval=interval::evaluate(roots,work,value,used)?;
        self.finish(start,interval)
    }

    /// @brief 追加由来源直接给出的有理数，不申请算术区。
    pub(super) fn append_rational(
        &mut self, value: RationalInputLimbs<'_>, cancel: CancellationToken<'_>,
    ) -> Result<Value> {
        let start = self.words.push(0, cancel)?;
        self.words.push(0, cancel)?;
        write::append_rational(&mut self.words, value, cancel)?;
        // 系数和根内数为零，分母取一。
        self.words.extend(&[0, 0, 1, 1, 0, 0, 1, 1, 1, 1, 1, 1, 1], cancel)?;
        self.finish(start,interval::rational(value))
    }

    /// @brief 追加与一个严格正有理源根共享根基的两项表达式。
    pub(super) fn append_quadratic(
        &mut self, root: RationalInputLimbs<'_>, terms: [RationalInputLimbs<'_>; 2],
        cancel: CancellationToken<'_>,
    ) -> Result<Value> {
        let start = self.words.push(0, cancel)?;
        self.words.push(1, cancel)?;
        write::append_rational(&mut self.words, root, cancel)?;
        for term in terms { write::append_rational(&mut self.words, term, cancel)?; }
        for _ in 0..4 { self.words.extend(&[0, 0, 1, 1], cancel)?; }
        self.words.extend(&[1, 1, 1, 1, 1, 0, 0, 1, 1], cancel)?;
        self.finish(start,interval::quadratic(root,terms))
    }

    pub(super) fn integer(&mut self, value: i64, cancel: CancellationToken<'_>) -> Result<Value> {
        let absolute = value.unsigned_abs();
        let words = [absolute as u32, (absolute >> 32) as u32];
        let n = if words[1] != 0 { 2 } else { usize::from(words[0] != 0) };
        let sign = match value.cmp(&0) {
            core::cmp::Ordering::Equal => cosmos_numeric::IntegerSign::Zero,
            core::cmp::Ordering::Less => cosmos_numeric::IntegerSign::Negative,
            core::cmp::Ordering::Greater => cosmos_numeric::IntegerSign::Positive,
        };
        self.append_rational(RationalInputLimbs { sign, numerator: &words[..n], denominator: &[1] }, cancel)
    }

    fn finish(&mut self, start: usize,bounds:Bounds) -> Result<Value> {
        let length = u32::try_from(self.words.len() - start - 1).map_err(|_| capacity_error())?;
        self.words.as_mut_slice()[start] = length;
        Ok(Value(u32::try_from(start).map_err(|_| capacity_error())?,bounds))
    }
}

impl Value {
    pub(super) const UNSET: Self = Self(u32::MAX,Bounds::UNKNOWN);

    pub(super) fn relocated(self, start: u32) -> Result<Self> {
        Ok(Self(self.0.checked_add(start).ok_or_else(capacity_error)?,self.1))
    }

    pub(super) fn position(self) -> u32 { self.0 }

    pub(super) fn separates(self,other:Self) -> Option<core::cmp::Ordering> {self.1.separates(other.1)}

    pub(super) fn bounds(self) -> Option<[i64; 2]> { self.1.scaled() }
}
