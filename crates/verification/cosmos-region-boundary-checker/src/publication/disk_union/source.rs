use crate::{Disk, error::{rejected, require}};
use cosmos_foundation::Result;
use cosmos_intersection::{ArcDirection, PointInput, PrimitiveFragment, QuadraticInputLimbs, RationalInputLimbs};
use cosmos_numeric::{IntegerSign, RationalRef};

/// 核对真实圆载体的三个规范分数。以交叉乘法绑定原始圆心和平方直径，
/// 与构造端的约分和锚点编码独立。
pub(super) fn circle([x, y, r2]: [RationalInputLimbs<'_>; 3], source: Disk) -> Result<()> {
    let diameter = i128::from(source.diameter_nm);
    require(diameter > 0)?;
    require(matches_ratio(x, i128::from(source.center.x()), 1)
        && matches_ratio(y, i128::from(source.center.y()), 1)
        && matches_ratio(r2, diameter * diameter, 4))
}

pub(super) fn anchor([x, y]: [QuadraticInputLimbs<'_>; 2], source: Disk, west: bool) -> Result<()> {
    let diameter = i128::from(source.diameter_nm);
    let expected_x = 2 * i128::from(source.center.x()) + if west { -diameter } else { diameter };
    require(x.radical.is_none() && y.radical.is_none()
        && matches_ratio(x.center, expected_x, 2) && matches_ratio(y.center, i128::from(source.center.y()), 1))
}

/// @brief 从确实送往通用填充的两个无写别名片段核验原闭盘。
/// @post 两个互补逆时针精确半圆，绕数在盘内为一、盘外为零。
/// @complexity 每组检查固定数目小分数，O(1) 时间和空间，无分配。
pub(super) fn contour(halves: [PrimitiveFragment<'_, '_, '_>; 2], source: Disk) -> Result<()> {
    for (index, half) in halves.into_iter().enumerate() {
        let PrimitiveFragment::Arc {
            circle: curve, endpoints, direction: ArcDirection::Counterclockwise,
        } = half else { return Err(rejected()); };
        circle([curve.h, curve.k, curve.radius_squared].map(limbs), source)?;
        for (end, PointInput { x, y }) in endpoints.into_iter().enumerate() {
            require(x.radicand().is_none() && y.radicand().is_none())?;
            anchor([x.center(), y.center()].map(|value| QuadraticInputLimbs {
                center: limbs(value), radical: None,
            }), source, end == index)?;
        }
    }
    Ok(())
}

fn limbs<'a>(value: &'a RationalRef<'_, '_>) -> RationalInputLimbs<'a> {
    RationalInputLimbs {
        sign: value.numerator().sign(),
        numerator: value.numerator().magnitude().limbs(),
        denominator: value.denominator().limbs(),
    }
}

fn matches_ratio(actual: RationalInputLimbs<'_>, num: i128, den: i128) -> bool {
    let &[d @ (1 | 2 | 4)] = actual.denominator else { return false; };
    let magnitude = match actual.numerator {
        [] => 0,
        [n] if *n != 0 => i128::from(*n),
        [low, high] if *high != 0 => (i128::from(*high) << 32) | i128::from(*low),
        _ => return false,
    };
    if d != 1 && magnitude % 2 == 0 { return false; }
    let signed = match actual.sign {
        IntegerSign::Zero if magnitude == 0 => 0,
        IntegerSign::Negative if magnitude != 0 => -magnitude,
        IntegerSign::Positive if magnitude != 0 => magnitude,
        _ => return false,
    };
    signed * den == num * i128::from(d)
}
