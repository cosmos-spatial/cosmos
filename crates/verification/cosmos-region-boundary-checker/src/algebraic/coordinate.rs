use cosmos_region_boundary::inset::Coordinate;

mod value;
use value::Value;

/// 精确代数标量。量纲由使用该值的几何字段给出。不同表达式可能表示同一个值。
#[derive(Clone, Copy, Debug)]
pub struct AlgebraicCoordinate(Value);

impl AlgebraicCoordinate {
    /// 采用 `constant + numerator / √radicand` 表达时返回三个参数。平方根取正实根。
    pub fn radical_quotient(self) -> Option<(i64, i128, u64)> {
        match self.0 { Value::Quotient(c, n, d) => Some((c, n, d)), _ => None }
    }

    /// 采用 `(constant + weights[0]√roots[0] + weights[1]√roots[1]) / denominator`
    /// 表达时返回四项。分母及两个根内数均严格为正，根允许相关。
    pub fn radical_sum(self) -> Option<(i128, [i64; 2], [u64; 2], u64)> {
        match self.0 { Value::Sum(value) => Some(value.parts()), _ => None }
    }

    pub(super) fn integer(value: i64) -> Self { Self(Value::Quotient(value, 0, 1)) }

    pub(super) fn expression(constant: i64, numerator: i128, radicand: u64) -> Self {
        if numerator == 0 { Self::integer(constant) }
        else { Self(Value::Quotient(constant, numerator, radicand)) }
    }

    pub(super) fn from_inset(value: Coordinate) -> Self { Self(Value::Sum(value)) }

    pub(super) fn rational_fraction(self) -> Option<(i128, u64)> {
        match self.0 {
            Value::Quotient(c, n, d) => {
                let root = d.isqrt();
                (root > 0 && root * root == d).then(|| (i128::from(c) * i128::from(root) + n, root))
            },
            Value::Sum(value) => Some((value.rational_numerator()?, value.parts().3)),
        }
    }
}
