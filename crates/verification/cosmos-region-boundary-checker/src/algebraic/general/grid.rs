use super::{
    boolean::read_compact_scalar, evaluate::Evaluator, geometry::Geometry,
    numbers::{Numbers, ValueRef, coordinate_bounds, frozen_bounds},
    view::AlgebraicScalarView,
};
use crate::{algebraic::AlgebraicCoordinate, error::{capacity_error, observe}};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_intersection::{QuadraticInputLimbs, RationalInputLimbs};
use cosmos_numeric::{FieldStorage, IntegerSign, QuadraticBranch, RationalRef};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::{cmp::Ordering, mem::size_of};

const SCALE: i128 = 1 << 24;
const ZERO: RationalInputLimbs<'static> = RationalInputLimbs {
    sign: IntegerSign::Zero, numerator: &[], denominator: &[1],
};
const ONE: RationalInputLimbs<'static> = RationalInputLimbs {
    sign: IntegerSign::Positive, numerator: &[1], denominator: &[1],
};
const NEGATIVE_ONE: RationalInputLimbs<'static> = RationalInputLimbs {
    sign: IntegerSign::Negative, ..ONE
};

/// 网格转换借用实际已发布数值域。库内入口只用于导出派生数据。
#[derive(Clone, Copy)]
pub enum GridScalar<'a> {
    Integer(i64),
    Quadratic(QuadraticInputLimbs<'a>),
    Compact(AlgebraicCoordinate),
    General(AlgebraicScalarView<'a>),
}

impl<'a> GridScalar<'a> {
    pub fn rational(value: RationalInputLimbs<'a>) -> Self {
        Self::Quadratic(QuadraticInputLimbs { center: value, radical: None })
    }

    pub fn positive_root(value: RationalInputLimbs<'a>) -> Self {
        Self::Quadratic(QuadraticInputLimbs {
            center: ZERO, radical: Some((QuadraticBranch::Positive, value)),
        })
    }

    fn small_fraction(self) -> Option<(i128, i128)> {
        match self {
            Self::Integer(n) => Some((i128::from(n), 1)),
            Self::Quadratic(v) if v.radical.is_none() => fraction(v.center),
            Self::Compact(v) => v.rational_fraction().map(|(n, d)| (n, i128::from(d))),
            Self::General(v) if v.0.root_count() == 0 => {
                let [a, b, _, d] = [0, 1, 2, 3].map(|part| v.0.coefficient(part, 0).ok());
                let d = d?;
                if !matches!(b?.sign, IntegerSign::Zero) || d.numerator != [1] || d.denominator != [1] {
                    return None;
                }
                fraction(a?)
            }
            _ => None,
        }
    }

    fn bounds(self) -> Result<Option<[i64; 2]>> {
        match self {
            Self::Integer(n) => Ok(n.checked_mul(SCALE as i64).map(|n| [n; 2])),
            Self::Quadratic(v) => Ok(coordinate_bounds(v)),
            Self::General(v) => frozen_bounds(v.0),
            Self::Compact(_) => Ok(None),
        }
    }
}

/// 网格导出独占的精确算术区。高次比较复用已发布代数数的正根分支及精确比较。
pub struct GridArithmetic<'l, 'c> {
    eval: Evaluator<'l, 'c>,
}

impl<'l, 'c> GridArithmetic<'l, 'c> {
    pub fn new(ledger: &'l ResourceLedger, cancel: CancellationToken<'c>) -> Self {
        Self { eval: Evaluator::new(ledger, cancel) }
    }

    /// 计入四根比较的符号降层和转接控制。幅值和局部记录动态申请另计。
    pub fn control_bytes() -> u64 {
        size_of::<(
            [Self; 2], [Geometry<'_, '_>; 4], [Numbers<'_>; 4],
            [BudgetedScratch<'_, u32>; 8], [FieldStorage<'_, 22>; 8],
            [[Option<RationalRef<'_, '_>>; 16]; 16], [[u32; 32]; 4], [usize; 128],
        )>() as u64
    }

    /// @brief 精确量化坐标到 origin + k·pitch，返回 i64 格号。半格选偶数格号。
    /// @pre pitch 为正整纳米。坐标来自有效的已发布几何。
    /// @post 格号与对应整纳米坐标均可表示为 i64。超域返回 CoordinateOutOfRange。
    /// @complexity 小有理或定点外包在同一舍入单元时 O(1)。其余至多 65 次精确半格比较，
    /// 按实际数值位长计费。谓词复用同一受控工作区，二分不随格数分配记录。
    /// @thread_safety 工作区仅由本次导出独占。原值只读。
    pub fn round(&mut self, scalar: GridScalar<'_>, origin: i64, pitch: u32) -> Result<i64> {
        observe(self.eval.cancel)?;
        if pitch == 0 { return Err(Error::new(ErrorCode::ContractMismatch)); }
        let (origin, pitch) = (i128::from(origin), i128::from(pitch));
        if let Some((n, d)) = scalar.small_fraction()
            && let Some(hit) = round_fraction(n, d, origin, pitch)
        {
            return in_range(hit, origin, pitch);
        }
        let mut low = i128::from(i64::MIN) - 1;
        let mut high = i128::from(i64::MAX) + 1;
        let bounds = scalar.bounds()?;
        if let Some([a, b]) = bounds {
            low = round_fraction(i128::from(a), SCALE, origin, pitch).ok_or_else(capacity_error)?;
            high = round_fraction(i128::from(b), SCALE, origin, pitch).ok_or_else(capacity_error)?;
        }
        if low != high {
            let mut imported = Geometry::new(self.eval.ledger, self.eval.cancel)?;
            let value = read(scalar, &mut imported)?;
            if bounds.is_none() && let Some([a, b]) = frozen_bounds(value)? {
                low = round_fraction(i128::from(a), SCALE, origin, pitch).ok_or_else(capacity_error)?;
                high = round_fraction(i128::from(b), SCALE, origin, pitch).ok_or_else(capacity_error)?;
            }
            while low < high {
                let index = low + (high - low) / 2;
                let twice_midpoint = 2 * (origin + index * pitch) + pitch;
                let words = RationalRecord::new(twice_midpoint);
                let midpoint = words.half_view()?;
                let order = self.eval.compare_views(value, midpoint)?;
                if order == Ordering::Less || order == Ordering::Equal && index % 2 == 0 {
                    high = index;
                } else {
                    low = index + 1;
                }
            }
        }
        in_range(low, origin, pitch)
    }

    /// 比较真值。严格分开的有证外包可提前结束，重叠时执行精确谓词。
    pub fn compare(&mut self, a: GridScalar<'_>, b: GridScalar<'_>) -> Result<Ordering> {
        observe(self.eval.cancel)?;
        if let (Some((a, b)), Some((c, d))) = (a.small_fraction(), b.small_fraction())
            && let (Some(left), Some(right)) = (a.checked_mul(d), c.checked_mul(b))
        {
            return Ok(left.cmp(&right));
        }
        if let (Some([a0, a1]), Some([b0, b1])) = (a.bounds()?, b.bounds()?) {
            if a1 < b0 { return Ok(Ordering::Less); }
            if b1 < a0 { return Ok(Ordering::Greater); }
        }
        let mut left = Geometry::new(self.eval.ledger, self.eval.cancel)?;
        let mut right = Geometry::new(self.eval.ledger, self.eval.cancel)?;
        self.eval.compare_views(read(a, &mut left)?, read(b, &mut right)?)
    }
}

fn read<'a>(scalar: GridScalar<'a>, storage: &'a mut Geometry<'_, '_>) -> Result<ValueRef<'a>> {
    let cancel = storage.eval.cancel;
    let value = match scalar {
        GridScalar::General(value) => return Ok(value.0),
        GridScalar::Integer(n) => storage.numbers.integer(n, cancel)?,
        GridScalar::Compact(value) => read_compact_scalar(storage, value)?,
        GridScalar::Quadratic(QuadraticInputLimbs { center, radical }) => match radical {
            Some((branch, root)) => {
                let weight = if matches!(branch, QuadraticBranch::Positive) { ONE } else { NEGATIVE_ONE };
                storage.numbers.append_quadratic(root, [center, weight], cancel)?
            }
            None => storage.numbers.append_rational(center, cancel)?,
        },
    };
    storage.numbers.get(value)
}

fn fraction(rational: RationalInputLimbs<'_>) -> Option<(i128, i128)> {
    fn magnitude(words: &[u32]) -> Option<i128> {
        if words.len() > 3 { return None; }
        Some(words.iter().rev().fold(0, |value, &word| (value << 32) | i128::from(word)))
    }
    let n = magnitude(rational.numerator)?;
    let d = magnitude(rational.denominator)?;
    Some((if matches!(rational.sign, IntegerSign::Negative) { -n } else { n }, d))
}

fn round_fraction(n: i128, d: i128, origin: i128, pitch: i128) -> Option<i128> {
    let numerator = n.checked_sub(origin.checked_mul(d)?)?;
    let denominator = pitch.checked_mul(d)?;
    let index = numerator.checked_div_euclid(denominator)?;
    let rest = numerator.rem_euclid(denominator);
    let order = rest.cmp(&(denominator - rest));
    Some(index + i128::from(order == Ordering::Greater || order == Ordering::Equal && index % 2 != 0))
}

fn in_range(index: i128, origin: i128, pitch: i128) -> Result<i64> {
    let error = || Error::new(ErrorCode::CoordinateOutOfRange);
    let grid = i64::try_from(index).map_err(|_| error())?;
    i64::try_from(origin + i128::from(grid) * pitch).map_err(|_| error())?;
    Ok(grid)
}

/// 半格阈值以约分后的普通有理值在栈中转接，无新增动态载荷。
struct RationalRecord {
    words: [u32; 23],
    len: usize,
}

impl RationalRecord {
    fn new(twice: i128) -> Self {
        let (n, d) = if twice % 2 == 0 { (twice / 2, 1) } else { (twice, 2) };
        let magnitude = n.unsigned_abs();
        let limbs = core::array::from_fn::<_, 4, _>(|i| (magnitude >> (32 * i)) as u32);
        let count = limbs.iter().rposition(|&word| word != 0).map_or(0, |i| i + 1);
        let mut words = [0; 23];
        words[1..4].copy_from_slice(&[if n < 0 { 2 } else { u32::from(n != 0) }, count as u32, 1]);
        words[4..4 + count].copy_from_slice(&limbs[..count]);
        words[4 + count..18 + count].copy_from_slice(&[d, 0, 0, 1, 1, 0, 0, 1, 1, 1, 1, 1, 1, 1]);
        Self { words, len: 18 + count }
    }

    fn half_view(&self) -> Result<ValueRef<'_>> { ValueRef::new(&self.words[..self.len]) }
}


#[cfg(test)]
mod tests;
