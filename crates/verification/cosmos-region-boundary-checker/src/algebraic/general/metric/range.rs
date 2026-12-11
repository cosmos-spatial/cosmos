//! 使用整数二进区间过滤。未知或重叠的区间交回精确数值计算。
use cosmos_intersection::RationalInputLimbs;
use cosmos_numeric::IntegerSign;
use core::cmp::Ordering::{self, Equal, Greater, Less};

/// 两端同乘 2^exponent，端点绝对值至多 2^61。
/// 加减使用有向移位，乘除使用 i128，非负根使用 u128。所有输入规模均受相同尾数界保护。
#[derive(Clone, Copy, Debug)]
pub(super) struct Range {
    bounds: [i64; 2],
    exponent: i64,
}

impl Range {
    pub(super) const ZERO: Self = Self { bounds: [0; 2], exponent: 0 };
    pub(super) const ONE: Self = Self { bounds: [1 << 60; 2], exponent: -60 };

    pub(super) fn rational(value: RationalInputLimbs<'_>) -> Option<Self> {
        if matches!(value.sign, IntegerSign::Zero) { return Some(Self::ZERO); }
        let magnitude = leading(value.numerator)?;
        let quotient = if value.denominator == [1] { magnitude } else {
            magnitude.div(leading(value.denominator)?)?
        };
        Some(if matches!(value.sign, IntegerSign::Negative) { quotient.neg() } else { quotient })
    }

    fn normalize([lo, hi]: [i128; 2], mut exponent: i64) -> Option<Self> {
        let bits = 128 - lo.unsigned_abs().max(hi.unsigned_abs()).leading_zeros();
        if bits == 0 { return Some(Self::ZERO); }
        let shift = i64::from(bits) - 61;
        exponent = exponent.checked_add(shift)?;
        let [lo, hi] = if shift < 0 { [lo << -shift, hi << -shift] } else { [floor(lo, shift), ceil(hi, shift)] };
        let bounds = [i64::try_from(lo).ok()?, i64::try_from(hi).ok()?];
        Some(Self { bounds, exponent })
    }

    fn neg(self) -> Self { Self { bounds: [-self.bounds[1], -self.bounds[0]], exponent: self.exponent } }

    pub(super) fn add(self, b: Self) -> Option<Self> {
        let exponent = self.common_exponent(b);
        let [a0, a1] = self.align(exponent);
        let [b0, b1] = b.align(exponent);
        Self::normalize([a0 + b0, a1 + b1], exponent)
    }

    pub(super) fn sub(self, b: Self) -> Option<Self> { self.add(b.neg()) }

    pub(super) fn mul(self, b: Self) -> Option<Self> {
        let exponent = self.exponent.checked_add(b.exponent)?;
        let [a, b, c, d] = corners(self, b, |x, y| x * y);
        Self::normalize([a.min(b).min(c).min(d), a.max(b).max(c).max(d)], exponent)
    }

    pub(super) fn div(self, b: Self) -> Option<Self> {
        if b.bounds[0] <= 0 { return None; }
        // 两个操作数各至多 62 位，左移 62 位后仍在有符号 i128 内。
        let exponent = self.exponent.checked_sub(b.exponent)?.checked_sub(62)?;
        let [lo, hi] = corners(self, b, |x, y| {
            let p = x << 62;
            let q = p.div_euclid(y);
            (q, q + i128::from(p.rem_euclid(y) != 0))
        }).into_iter().fold([i128::MAX, i128::MIN], |[lo, hi], (a, b)| [lo.min(a), hi.max(b)]);
        Self::normalize([lo, hi], exponent)
    }

    /// @pre 调用者只在实际被开方值非负时使用区间。可裁掉外包里的负端。
    pub(super) fn sqrt(self) -> Option<Self> {
        let [lo, hi] = self.bounds;
        let lo = u128::try_from(lo.max(0)).ok()?;
        let hi = u128::try_from(hi).ok()?;
        let exponent = self.exponent.div_euclid(2).checked_sub(31)?;
        let shift = 62 + self.exponent.rem_euclid(2);
        // 先把指数分成偶数部分及一位余数。扩大被开方尾数再整数取根，最多 125 位。
        let [lo, hi] = [lo << shift, hi << shift];
        let upper = hi.isqrt();
        let ceiling = upper + u128::from(upper * upper != hi);
        Self::normalize([i128::try_from(lo.isqrt()).ok()?, i128::try_from(ceiling).ok()?], exponent)
    }

    /// 只有严格分离，或两个完全相同的单点区间，才能签发精确次序。
    pub(super) fn compare(self, b: Self) -> Option<Ordering> {
        let [x, y] = self.bounds;
        let [u, v] = b.bounds;
        let cmp = |a, c| compare_endpoints(a, self.exponent, c, b.exponent);
        if cmp(y, u) == Less { Some(Less) }
        else if cmp(x, v) == Greater { Some(Greater) }
        else if x == y && u == v && cmp(x, u) == Equal { Some(Equal) }
        else { None }
    }

    pub(super) fn join(self, b: Self) -> Self {
        let exponent = self.common_exponent(b);
        let [a0, a1] = self.align(exponent);
        let [b0, b1] = b.align(exponent);
        // 对齐只右移或保持原尾数，向外移位不会越过原尾数许可。
        Self { bounds: [a0.min(b0) as i64, a1.max(b1) as i64], exponent }
    }

    /// 转为空间树共用的 2^24 分母闭盒。端点越出 i64 时关闭该轴过滤。
    pub(super) fn fixed(self) -> Option<[i64; 2]> {
        let exponent = self.exponent.checked_add(24)?;
        let [lo, hi] = self.bounds.map(i128::from);
        let [lo, hi] = if exponent >= 0 {
            [shift_left(lo, exponent)?, shift_left(hi, exponent)?]
        } else {
            let shift = -exponent; // 已加 24，因此指数严格大于 i64::MIN。
            [floor(lo, shift), ceil(hi, shift)]
        };
        Some([i64::try_from(lo).ok()?, i64::try_from(hi).ok()?])
    }

    fn common_exponent(self, other: Self) -> i64 {
        if self.bounds == [0; 2] { other.exponent }
        else if other.bounds == [0; 2] { self.exponent }
        else { self.exponent.max(other.exponent) }
    }

    fn align(self, exponent: i64) -> [i128; 2] {
        if self.bounds == [0; 2] { return [0; 2]; }
        // 调用方选择不小于两侧的指数。正差超过 i64 时，移位已远超尾数位长。
        let shift = exponent.checked_sub(self.exponent).unwrap_or(128);
        let [lo, hi] = self.bounds.map(i128::from);
        [floor(lo, shift), ceil(hi, shift)]
    }
}

fn leading(words: &[u32]) -> Option<Range> {
    let (&high, rest) = words.split_last()?;
    let Some((&low, tail)) = rest.split_last() else {
        return Range::normalize([i128::from(high); 2], 0);
    };
    let top = i128::from((u64::from(high) << 32) | u64::from(low));
    // 低字即使全非零，除以对应的二幂后也严格小于一。
    let upper = top + i128::from(!tail.is_empty());
    Range::normalize([top, upper], i64::try_from(tail.len()).ok()?.checked_mul(32)?)
}

fn corners<T>(a: Range, b: Range, compute: impl Fn(i128, i128) -> T) -> [T; 4] {
    let [a, c] = a.bounds.map(i128::from);
    let [b, d] = b.bounds.map(i128::from);
    [compute(a, b), compute(a, d), compute(c, b), compute(c, d)]
}

fn floor(value: i128, shift: i64) -> i128 {
    if shift >= 128 { -i128::from(value < 0) } else { value >> shift }
}

fn ceil(value: i128, shift: i64) -> i128 {
    if shift >= 128 { i128::from(value > 0) }
    else {
        let f = value >> shift;
        f + i128::from((f << shift) != value)
    }
}

fn shift_left(value: i128, shift: i64) -> Option<i128> {
    if value == 0 { return Some(0); }
    let power = 1i128.checked_shl(u32::try_from(shift).ok()?)?;
    if power <= 0 { return None; }
    value.checked_mul(power)
}

fn compare_endpoints(a: i64, ae: i64, b: i64, be: i64) -> Ordering {
    if ae == be || a.signum() != b.signum() || a == 0 { return a.cmp(&b); }
    let [am, bm] = [a.unsigned_abs(), b.unsigned_abs()];
    let length = |value: u64, exponent: i64| i128::from(exponent) + i128::from(64 - value.leading_zeros());
    let order = match length(am, ae).cmp(&length(bm, be)) {
        Equal if ae < be => u128::from(am).cmp(&(u128::from(bm) << (be - ae))),
        Equal => (u128::from(am) << (ae - be)).cmp(&u128::from(bm)),
        other => other,
    };
    if a < 0 { order.reverse() } else { order }
}

#[cfg(test)]
mod tests;
