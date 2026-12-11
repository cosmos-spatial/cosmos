use core::cmp::Ordering;

/// 窗口策略的定宽精确有理数。分母恒正且互素，算术中间量为受检 i128。
/// 约分后超出 i64 时由资格扫描返回通用策略。源坐标另受适配器位宽限制。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClipRational {
    numerator: i64,
    denominator: i64,
}

impl ClipRational {
    pub const ZERO: Self = Self { numerator: 0, denominator: 1 };

    pub fn new(mut numerator: i128, mut denominator: i128) -> Option<Self> {
        if denominator == 0 { return None; }
        if denominator < 0 {
            (numerator, denominator) = (numerator.checked_neg()?, denominator.checked_neg()?);
        }
        let mut a = numerator.unsigned_abs();
        let mut b = denominator as u128;
        while b != 0 { (a, b) = (b, a % b); }
        let divisor = i128::try_from(a).ok()?;
        Some(Self {
            numerator: i64::try_from(numerator / divisor).ok()?,
            denominator: i64::try_from(denominator / divisor).ok()?,
        })
    }

    pub fn parts(self) -> [i64; 2] { [self.numerator, self.denominator] }

    pub fn add(self, other: Self) -> Option<Self> {
        let (a, b, d) = self.cross(other);
        Self::new(a.checked_add(b)?, d)
    }

    pub fn sub(self, other: Self) -> Option<Self> {
        let (a, b, d) = self.cross(other);
        Self::new(a.checked_sub(b)?, d)
    }

    pub fn mul(self, other: Self) -> Option<Self> {
        Self::new(i128::from(self.numerator) * i128::from(other.numerator),
            i128::from(self.denominator) * i128::from(other.denominator))
    }

    pub fn div(self, other: Self) -> Option<Self> {
        Self::new(i128::from(self.numerator) * i128::from(other.denominator),
            i128::from(self.denominator) * i128::from(other.numerator))
    }

    pub fn square(self) -> Option<Self> { self.mul(self) }

    pub fn square_root(self) -> Option<Self> {
        let n = u64::try_from(self.numerator).ok()?;
        let d = self.denominator as u64;
        let (a, b) = (n.isqrt(), d.isqrt());
        (a * a == n && b * b == d).then_some(Self { numerator: a as i64, denominator: b as i64 })
    }

    fn cross(self, other: Self) -> (i128, i128, i128) {
        let (a, b) = (i128::from(self.denominator), i128::from(other.denominator));
        (i128::from(self.numerator) * b, i128::from(other.numerator) * a, a * b)
    }
}

impl Ord for ClipRational {
    fn cmp(&self, other: &Self) -> Ordering {
        let (a, b, _) = self.cross(*other);
        a.cmp(&b)
    }
}

impl PartialOrd for ClipRational {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> { Some(self.cmp(other)) }
}
