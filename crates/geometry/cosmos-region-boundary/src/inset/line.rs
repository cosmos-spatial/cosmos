use super::{Coordinate, Exact};
use cosmos_foundation::{Error, ErrorCode, Result};
use core::cmp::Ordering;

/// 内部半平面 a*x+b*y≥c+r√(a²+b²)。位移系数受 P0 范围约束。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Line { a: i64, b: i64, c: i64, source: usize }

impl Line {
    pub fn from_points([x, y]: [i32; 2], [u, v]: [i32; 2], source: usize) -> Result<Self> {
        if [x, y, u, v].into_iter().any(|value| value.unsigned_abs() > 1_000_000_000) {
            return Err(Error::new(ErrorCode::CoordinateOutOfRange));
        }
        let mut a = i64::from(y) - i64::from(v);
        let mut b = i64::from(u) - i64::from(x);
        if a == 0 && b == 0 { return Err(Error::new(ErrorCode::ContractMismatch)); }
        let (mut p, mut q) = (a.abs(), b.abs());
        while q != 0 { (p, q) = (q, p % q); }
        a /= p;
        b /= p;
        Ok(Self { a, b, c: a * i64::from(x) + b * i64::from(y), source })
    }

    pub fn from_parts([a, b, c]: [i64; 3]) -> Option<Self> {
        (a.unsigned_abs() <= 2_000_000_000 && b.unsigned_abs() <= 2_000_000_000
            && c.unsigned_abs() <= 4_000_000_000_000_000_000 && (a != 0 || b != 0))
            .then_some(Self { a, b, c, source: usize::MAX })
    }

    pub fn parts(self) -> [i64; 3] { [self.a, self.b, self.c] }
    pub fn source(self) -> usize { self.source }
    pub fn side(self) -> i64 { self.b }
    pub fn norm_squared(self) -> u64 { (self.a * self.a + self.b * self.b) as u64 }

    pub fn slope_order(self, other: Self) -> Ordering {
        let left = -self.a * self.b.signum() * other.b.abs();
        let right = -other.a * other.b.signum() * self.b.abs();
        left.cmp(&right)
    }

    pub fn intercept_order(self, other: Self, r: u32, exact: &mut Exact<'_, '_>) -> Result<Ordering> {
        let [p, q] = [i128::from(other.b), i128::from(self.b)];
        let r = i128::from(r);
        let order = exact.linear(i128::from(self.c) * p - i128::from(other.c) * q,
            &[(r * p, self.norm_squared()), (-r * q, other.norm_squared())])?;
        Ok(if self.b.signum() == other.b.signum() { order } else { order.reverse() })
    }

    pub fn vertical(x: i32, right: bool) -> Self {
        let a = if right { -1 } else { 1 };
        Self { a, b: 0, c: i64::from(x) * a, source: usize::MAX }
    }

    pub(super) fn vertical_x(self, r: u32) -> Result<i64> {
        // 投影界用单位法向构造，因而横坐标为原极值加减半径。
        if self.b != 0 || self.a.abs() != 1 { return Err(invariant()); }
        Ok(self.a * (self.c + i64::from(r)))
    }

    /// @brief 用 Cramer 公式读取两个非平行真实支的唯一交点。
    /// @pre P0 差分法向，每个分量≤2×10⁹；常数绝对值≤4×10¹⁸。
    /// @post 坐标共享两个正根及严格正分母。常数分子 <2⁹⁴，根系数绝对值 <2⁶³。
    /// @complexity O(1) 固定宽整数操作，无分配。
    pub fn intersection(self, other: Self, radius: u32) -> Option<[Coordinate; 2]> {
        let den = self.a * other.b - other.a * self.b;
        if den == 0 { return None; }
        let signs = den.signum();
        let r = i64::from(radius);
        let roots = [self.norm_squared(), other.norm_squared()];
        let coord = |u: i64, v: i64| Coordinate {
            constant: (i128::from(u) * i128::from(self.c) + i128::from(v) * i128::from(other.c))
                * i128::from(signs),
            weights: [(u * r) * signs, (v * r) * signs],
            roots, denominator: den.unsigned_abs(),
        };
        Some([coord(other.b, -self.b), coord(-other.a, self.a)])
    }

    /// 以实际相交点代入第三半平面。数值上界来自三行 P0 线系数。
    pub fn at_point(self, [x, y]: [Coordinate; 2], radius: u32, exact: &mut Exact<'_, '_>) -> Result<Ordering> {
        if x.denominator != y.denominator || x.roots != y.roots { return Err(invariant()); }
        let a = i128::from(self.a);
        let b = i128::from(self.b);
        let den = i128::from(x.denominator);
        let constant = a * x.constant + b * y.constant - i128::from(self.c) * den;
        exact.linear(constant, &[
            (a * i128::from(x.weights[0]) + b * i128::from(y.weights[0]), x.roots[0]),
            (a * i128::from(x.weights[1]) + b * i128::from(y.weights[1]), x.roots[1]),
            (-i128::from(radius) * den, self.norm_squared()),
        ])
    }

    /// P0 三态定位用符号优先的平方比较。两个被平方数均在 u128 域内。
    pub fn locate(self, [x, y]: [i32; 2], radius: u32) -> Ordering {
        let residual = i128::from(self.a) * i128::from(x) + i128::from(self.b) * i128::from(y) - i128::from(self.c);
        if residual < 0 { return Ordering::Less; }
        let lhs = residual as u128;
        let radius = u128::from(radius);
        (lhs * lhs).cmp(&(radius * radius * u128::from(self.norm_squared())))
    }
}

pub(super) fn invariant() -> Error { Error::new(ErrorCode::InternalInvariantViolation) }
