use super::determinant::{self, integer_order};
use crate::{
    CanonicalCarrier, PointInput, RationalLineInput, event_merge::compare::Comparison,
    segment_order::scalar,
};
use cosmos_foundation::Result;
use cosmos_numeric::QuadraticRef;
use core::cmp::Ordering;

/// 从同批原子开边端部取得的向外分支。反向依据开边参考方向。
pub(crate) struct Germ<'a, 'n, 'd> {
    pub(crate) carrier: CanonicalCarrier<'a, 'n, 'd>,
    pub(crate) reversed: bool,
}

impl Germ<'_, '_, '_> {
    /// 相对直线 (B,−A) 或圆 J(P−C) 基向量的翻转位。
    fn negated_direction(&self) -> bool {
        match self.carrier {
            CanonicalCarrier::Line(line) => line_base_is_reversed(line) ^ self.reversed,
            CanonicalCarrier::Circle(_) => self.reversed,
        }
    }

    pub(crate) fn lower_half(&self, point: PointInput<'_, '_, '_>, cmp: &mut Comparison<'_, '_>) -> Result<bool> {
        let (y, x) = match self.carrier {
            CanonicalCarrier::Line(line) => (
                integer_order(line.a.numerator().sign()).reverse(),
                integer_order(line.b.numerator().sign()),
            ),
            CanonicalCarrier::Circle(circle) => {
                let y = cmp_scalar(point.x, &QuadraticRef::rational(circle.h), cmp)?;
                let x = if y == Ordering::Equal {
                    cmp_scalar(point.y, &QuadraticRef::rational(circle.k), cmp)?.reverse()
                } else {
                    Ordering::Equal
                };
                (y, x)
            }
        };
        // 基向量非零，翻转使其交换两个半开半平面。
        Ok((y.then(x) == Ordering::Less) ^ self.negated_direction())
    }

    fn curvature_sign(&self) -> Ordering {
        match self.carrier {
            CanonicalCarrier::Line(_) => Ordering::Equal,
            CanonicalCarrier::Circle(_) if self.reversed => Ordering::Less,
            CanonicalCarrier::Circle(_) => Ordering::Greater,
        }
    }
}

/// @brief 比较绑定同一精确点的向外直线或圆分支。
/// @pre 点属于两个载体，两分支均由真实非零原子开边端部给出，数值槽独占且已预检。
/// 先比较半平面，再比较行列式。同向时比较有向曲率，恰同局部分支时为 Equal。
/// @complexity 固定次有理运算及二次比较，保守时间 O(L³)、工作 O(L) 位。失败原传。
pub(crate) fn compare(
    left: Germ<'_, '_, '_>,
    right: Germ<'_, '_, '_>,
    point: PointInput<'_, '_, '_>,
    affine: &mut [u32],
    affine_limb_capacity: usize,
    cmp: &mut Comparison<'_, '_>,
) -> Result<Ordering> {
    let half = left.lower_half(point, cmp)?.cmp(&right.lower_half(point, cmp)?);
    if half != Ordering::Equal {
        return Ok(half);
    }
    let base = determinant::sign(left.carrier, right.carrier, point, affine, affine_limb_capacity, cmp)?;
    let det = if left.negated_direction() ^ right.negated_direction() { base.reverse() } else { base };
    if det != Ordering::Equal {
        return Ok(det.reverse());
    }
    let curvature = left.curvature_sign().cmp(&right.curvature_sign());
    if curvature != Ordering::Equal {
        return Ok(curvature);
    }
    if let (CanonicalCarrier::Circle(left_circle), CanonicalCarrier::Circle(right_circle)) =
        (left.carrier, right.carrier)
    {
        // 同号时 1/√ρ 随 ρ 反向排序，−1/√ρ 随 ρ 同向排序。
        let radii = cmp_scalar(
            &QuadraticRef::rational(left_circle.radius_squared),
            &QuadraticRef::rational(right_circle.radius_squared),
            cmp,
        )?;
        return Ok(if left.reversed { radii } else { radii.reverse() });
    }
    Ok(Ordering::Equal)
}

fn line_base_is_reversed(line: RationalLineInput<'_, '_, '_>) -> bool {
    integer_order(line.b.numerator().sign())
        .then(integer_order(line.a.numerator().sign()).reverse()) == Ordering::Less
}

fn cmp_scalar(
    left: &QuadraticRef<'_, '_, '_>,
    right: &QuadraticRef<'_, '_, '_>,
    cmp: &mut Comparison<'_, '_>,
) -> Result<Ordering> {
    scalar(left, right, cmp.workspace, cmp.capacity, cmp.cancel)
}
