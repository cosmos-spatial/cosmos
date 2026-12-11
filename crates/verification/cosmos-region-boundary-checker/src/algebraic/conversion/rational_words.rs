use crate::{algebraic::AlgebraicCoordinate, error::{capacity_error, rejected}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{IntegerSign, NaturalCapacity, RationalRef, integer_from_parts, natural_from_canonical_limbs};

#[derive(Clone, Copy)]
pub(super) struct RationalWords {
    numerator: [u32; 4],
    denominator: [u32; 2],
    sign: IntegerSign,
}

impl RationalWords {
    pub(super) const ZERO: Self = Self { numerator: [0; 4], denominator: [1, 0], sign: IntegerSign::Zero };

    /// @brief 转接可表示的有限根式，并约分至规范整数幅值。
    /// @pre 已检外扩或内缩结果的全部实际开边载体有理。内缩端点为有理线的 Cramer 交点。
    /// @complexity 固定 128 位分子、64 位分母的欧几里得算法，无分配。
    pub(super) fn encode(value: AlgebraicCoordinate) -> Result<Self> {
        let (n, d) = value.rational_fraction().ok_or_else(rejected)?;
        let (n, d) = reduce(n, d)?;
        let sign = if n == 0 { IntegerSign::Zero }
            else if n < 0 { IntegerSign::Negative } else { IntegerSign::Positive };
        let u = n.unsigned_abs();
        let numerator = [u as u32, (u >> 32) as u32, (u >> 64) as u32, (u >> 96) as u32];
        let denominator = [d as u32, (d >> 32) as u32];
        Ok(Self { numerator, denominator, sign })
    }

    pub(super) fn view(&self, cancel: CancellationToken<'_>) -> Result<RationalRef<'_, '_>> {
        let n = integer_from_parts(self.sign, natural_from_canonical_limbs(prefix(&self.numerator), cancel)?, cancel)?;
        let d = natural_from_canonical_limbs(prefix(&self.denominator), cancel)?;
        if self.denominator == [1, 0] { return RationalRef::from_unit_denominator(n, d, cancel); }
        let mut g = [0; 4];
        let mut x = [0; 5];
        let mut y = [0; 5];
        let mut r = [0; 5];
        RationalRef::check_reduced_parts(n, d, [&mut g, &mut x, &mut y, &mut r],
            &NaturalCapacity::for_max_bits(128)?, &NaturalCapacity::for_max_bits(129)?, cancel)
    }

    pub(super) fn bits(&self) -> u64 {
        let bits = |words: &[u32]| -> u64 {
            prefix(words).split_last().map_or(0, |(last, rest)| {
                (rest.len() as u64) * 32 + u64::from(u32::BITS - last.leading_zeros())
            })
        };
        bits(&self.numerator).max(bits(&self.denominator))
    }

    /// 检查实际送入 Region 的有理视图。该视图已独立核规范幅值及互素性。
    pub(super) fn matches(value: &RationalRef<'_, '_>, exact: AlgebraicCoordinate, sign: i128) -> Result<bool> {
        let (actual, d) = fraction(value)?;
        let (expected, e) = exact.rational_fraction().ok_or_else(rejected)?;
        let (d, e) = (i128::from(d), i128::from(e));
        let actual = sign * actual;
        // 先取整数商，余数的交叉积只用两个分母的宽度。检查路径不再约分。
        Ok(actual / d == expected / e && (actual % d) * e == (expected % e) * d)
    }

    pub(super) fn matches_squared_radius(
        value: &RationalRef<'_, '_>, radius: AlgebraicCoordinate,
    ) -> Result<bool> {
        let (base, shift, _) = radius.radical_quotient().ok_or_else(rejected)?;
        let (n, d) = fraction(value)?;
        Ok(base > 0 && shift == 0 && n == i128::from(d) * i128::from(base).pow(2))
    }
}

fn prefix(words: &[u32]) -> &[u32] {
    let len = words.iter().rposition(|&w| w != 0).map_or(0, |i| i + 1);
    &words[..len]
}

fn fraction(value: &RationalRef<'_, '_>) -> Result<(i128, u64)> {
    let integer = value.numerator();
    let unpack = |words: &[u32]| -> Result<u128> {
        if words.len() > 4 { return Err(rejected()); }
        Ok(words.iter().rev().fold(0u128, |n, &w| (n << 32) | u128::from(w)))
    };
    let magnitude = i128::try_from(unpack(integer.magnitude().limbs())?).map_err(|_| capacity_error())?;
    let n = if matches!(integer.sign(), IntegerSign::Negative) { -magnitude } else { magnitude };
    let d = u64::try_from(unpack(value.denominator().limbs())?).map_err(|_| capacity_error())?;
    Ok((n, d))
}

fn reduce(n: i128, d: u64) -> Result<(i128, u64)> {
    if d == 0 { return Err(rejected()); }
    let (mut a, mut b) = (d, (n.unsigned_abs() % u128::from(d)) as u64);
    while b != 0 { (a, b) = (b, a % b); }
    Ok((n / i128::from(a), d / a))
}
