use super::{kind::Relation, super::{PublishedRegionGeometry, RegionRational, separate::bounds::small_ratio}};
use crate::error::require;
use cosmos_foundation::Result;
use core::cmp::Ordering;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Quotient { n: i128, d: i128 }

impl Quotient {
    fn new(value: RegionRational<'_>) -> Option<Self> {
        let (n, d) = small_ratio(value)?;
        Some(Self { n, d: i128::from(d) })
    }

    fn sqrt(self) -> Option<Self> {
        let n = u64::try_from(self.n).ok()?;
        let d = u64::try_from(self.d).ok()?;
        let [r, q] = [n.isqrt(), d.isqrt()];
        (r > 0 && r * r == n && q * q == d).then_some(Self { n: i128::from(r), d: i128::from(q) })
    }

    fn cmp(self, other: Self) -> Ordering {
        let sign = self.n.signum().cmp(&other.n.signum());
        if sign != Ordering::Equal { return sign; }
        // 两个绝对幅值均不超过 u64::MAX，完整乘积可由 u128 表示。
        let result = (self.n.unsigned_abs() * other.d as u128).cmp(&(other.n.unsigned_abs() * self.d as u128));
        if self.n < 0 { result.reverse() } else { result }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Circle { center: [Quotient; 2], radius: Quotient }

impl Circle {
    /// 只借用已检有理载体。半径必须为正有理平方根，整数不是中心的准入条件。
    pub(super) fn read(geometry: PublishedRegionGeometry<'_>) -> Option<Self> {
        let PublishedRegionGeometry::Arc { h, k, radius_squared, .. } = geometry else { return None; };
        Some(Self { center: [Quotient::new(h)?, Quotient::new(k)?], radius: Quotient::new(radius_squared)?.sqrt()? })
    }

    /// @brief 以真实中心和半径构造向外扩的闭盒，只用于候选覆盖。
    /// 每个方向至多操作两个 u64 分量。溢出或超出 i64 表示许可时回一般路径。
    pub(super) fn bounds(self) -> Option<[[i64; 2]; 2]> {
        let radius = self.radius.n.div_euclid(self.radius.d)
            + i128::from(self.radius.n.rem_euclid(self.radius.d) != 0);
        let axis = |q: Quotient| {
            let floor = q.n.div_euclid(q.d);
            let ceil = floor + i128::from(q.n.rem_euclid(q.d) != 0);
            Some([i64::try_from(floor - radius).ok()?, i64::try_from(ceil + radius).ok()?])
        };
        Some([axis(self.center[0])?, axis(self.center[1])?])
    }

    /// @brief 对不同载体的两个真实公共点，判起点是否在有向中心线左侧。
    /// @pre 两交点不同，start_before_end 来自真实词典序的规范点号。
    /// 沿 CCW 距另一圆心平方的初始导数为 2·det(C_B−C_A,P−C_A)，
    /// 离开另一闭盘当且仅当起点在中心线左侧。根轴沿 (-dy,dx)，先比较 x，
    /// 中心连线水平时改由 y 区分两根。
    pub(super) fn arc_exterior(self, other: Self, start_before_end: bool) -> Option<bool> {
        let dy = other.center[1].cmp(self.center[1]);
        let plus_before_minus = if dy == Ordering::Equal {
            match other.center[0].cmp(self.center[0]) {
                Ordering::Equal => return None,
                order => order == Ordering::Less,
            }
        } else {
            dy == Ordering::Greater
        };
        Some(start_before_end == plus_before_minus)
    }

    /// @brief 判定外离或两种严格内含，并用原分数验证相应的严格不等式。
    /// @return 中间值超出定宽返回 None。严格横交须通过独立的内、外两项比较。
    /// @complexity 6 个分母，O(log D) 次定宽求余上界，D 为分母最大值。
    /// 公分母只为受检算术服务。所有分数保持原真值，不做坐标舍入。
    pub(super) fn relation(self, other: Self) -> Result<Option<Relation>> {
        let Some(proposed) = self.classify(other) else { return Ok(None); };
        if proposed == Relation::Contact { return Ok(Some(proposed)); }
        let Some(verified) = self.verify_relation(other, &proposed) else { return Ok(None); };
        require(verified)?;
        Ok(Some(proposed))
    }

    fn classify(self, other: Self) -> Option<Relation> {
        let [a, b] = [self, other].map(|c| [c.center[0], c.center[1], c.radius]);
        let mut denominator = 1;
        for q in a.into_iter().chain(b) {
            denominator = lcm(denominator, q.d)?;
        }
        let scaled = |q: Quotient| q.n.checked_mul(denominator / q.d);
        let [x, y, r] = a.map(scaled);
        let [u, v, s] = b.map(scaled);
        let [r, s] = [r?, s?];
        let d2 = square(x?.checked_sub(u?)?)?.checked_add(square(y?.checked_sub(v?)?)?)?;
        let outer = square(r.checked_add(s)?)?;
        let inner = square(r.checked_sub(s)?)?;
        if d2 > outer { return Some(Relation::Separate); }
        if d2 == outer || d2 == inner { return Some(Relation::Contact); }
        if d2 > inner { return Some(Relation::Crossing); }
        Some(if r > s { Relation::LeftContains } else { Relation::RightContains })
    }

    /// 逐轴相减和按半径符号交叉乘积，直接核实请求的不等式。独立于
    /// 产生候选的公分母选择、归一化向量、关系分支与左/右比较。
    fn verify_relation(self, other: Self, claim: &Relation) -> Option<bool> {
        let [x, y] = self.center;
        let [u, v] = other.center;
        let (dx, qx) = difference(x, u)?;
        let (dy, qy) = difference(y, v)?;
        let [a, b] = [self.radius, other.radius];
        let q = a.d.checked_mul(b.d)?;
        let d2 = square(dx.checked_mul(qy)?.checked_mul(q)?)?
            .checked_add(square(dy.checked_mul(qx)?.checked_mul(q)?)?)?;
        let limit = |n: i128| square(n.checked_mul(qx)?.checked_mul(qy)?);
        let outer = || a.n.checked_mul(b.d)?.checked_add(b.n.checked_mul(a.d)?);
        let inner = || difference(a, b).map(|(n, _)| n);
        match claim {
            Relation::Separate => Some(d2 > limit(outer()?)?),
            Relation::LeftContains => { let n = inner()?; Some(n > 0 && d2 < limit(n)?) }
            Relation::RightContains => { let n = inner()?; Some(n < 0 && d2 < limit(n)?) }
            Relation::Crossing => Some(d2 > limit(inner()?)? && d2 < limit(outer()?)?),
            Relation::Contact => None,
        }
    }
}

fn difference(a: Quotient, b: Quotient) -> Option<(i128, i128)> {
    Some((a.n.checked_mul(b.d)?.checked_sub(b.n.checked_mul(a.d)?)?, a.d.checked_mul(b.d)?))
}

fn square(n: i128) -> Option<u128> {
    let n = n.unsigned_abs();
    n.checked_mul(n)
}

fn lcm(a: i128, b: i128) -> Option<i128> {
    if a == b || b == 1 { return Some(a); }
    let (mut x, mut y) = (a, b);
    while y != 0 {
        (x, y) = (y, x % y);
    }
    (a / x).checked_mul(b)
}
