//! 共享二次域和载体关联；只物化有理残差与两根项的平方。
use crate::{
    CanonicalCarrier, PointInput, RationalCircleInput, RationalLineInput,
    overlap_preflight::observe,
    rational_steps::{calculate, root},
    segment_workspace::comparison,
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::{
    IntegerSign, QuadraticComparisonCapacity, QuadraticWorkspace, RationalRef, add_rational,
    mul_rational, sub_rational,
};

/// 先核点域，再核有理载体关联；同域的非零根项相消须异号且平方相等。
/// L 覆盖真实载体及端点各规范分量，四则统一按 f+g+1 位预检；圆残差≤11L+10，
/// 根项平方差≤10L+9，域乘积≤2L+1，均在已有 M/W 槽中。
/// 固定次精确有理运算，保守 O(L³) 时间/O(L) 工作；失败不建立端点资格。
/// 无近似、跨域四则、分配或共享写；工作区独占，原始错误保留。
pub(crate) fn check_line(
    point: PointInput<'_, '_, '_>,
    carriers: &RationalLineInput<'_, '_, '_>,
    buffer: &mut [u32],
    capacity: &QuadraticComparisonCapacity,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    if point_membership(point, CanonicalCarrier::Line(*carriers), buffer, capacity, cancel)? {
        Ok(())
    } else {
        Err(invalid())
    }
}

/// 核实共享域后检查正半径圆关联；工作量、精度和失败合同同 check_line。
pub(crate) fn check_circle(
    point: PointInput<'_, '_, '_>,
    carriers: &RationalCircleInput<'_, '_, '_>,
    buffer: &mut [u32],
    capacity: &QuadraticComparisonCapacity,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    if point_membership(point, CanonicalCarrier::Circle(*carriers), buffer, capacity, cancel)? {
        Ok(())
    } else {
        Err(invalid())
    }
}

/// @brief 核对坐标属于共享二次域且满足指定有理载体方程。
/// @pre 载体已验证非退化，初始化工作区覆盖全部分量许可且独占。
/// @return 域或方程不成立返回 false，底层算术、工作区和取消错误原传。
/// @complexity O(L³) 时间和 O(L) 位工作区，L 为最大分量许可。
pub(crate) fn point_membership(
    point: PointInput<'_, '_, '_>,
    carrier: CanonicalCarrier<'_, '_, '_>,
    buffer: &mut [u32],
    capacity: &QuadraticComparisonCapacity,
    cancel: CancellationToken<'_>,
) -> Result<bool> {
    observe(cancel)?;
    if !common_domain(point, buffer, capacity, cancel)? {
        return Ok(false);
    }
    point_on_carrier(point, carrier, buffer, capacity, cancel)
}

/// 已确认点的坐标共享二次域且载体合法时，只检查有理载体方程。
pub(crate) fn point_on_carrier(
    point: PointInput<'_, '_, '_>,
    carrier: CanonicalCarrier<'_, '_, '_>,
    buffer: &mut [u32],
    capacity: &QuadraticComparisonCapacity,
    cancel: CancellationToken<'_>,
) -> Result<bool> {
    match carrier {
        CanonicalCarrier::Line(line) => on_line(point, &line, buffer, capacity, cancel),
        CanonicalCarrier::Circle(circle) => on_circle(point, &circle, buffer, capacity, cancel),
    }
}

pub(crate) fn common_domain(
    point: PointInput<'_, '_, '_>,
    buffer: &mut [u32],
    capacity: &QuadraticComparisonCapacity,
    cancel: CancellationToken<'_>,
) -> Result<bool> {
    if let (Some(b), Some(d)) = (point.x.radicand(), point.y.radicand()) {
        let QuadraticWorkspace {
            comparisons: [mut c0, mut c1, ..],
            mut arithmetic,
        } = comparison(buffer, capacity);
        let product = calculate(mul_rational, b, d, &mut c0, &mut arithmetic, cancel)?;
        return Ok(root(&product, &mut c1, &mut arithmetic, cancel)?.is_some());
    }
    Ok(true)
}

fn on_line(
    p: PointInput<'_, '_, '_>,
    input: &RationalLineInput<'_, '_, '_>,
    buffer: &mut [u32],
    capacity: &QuadraticComparisonCapacity,
    cancel: CancellationToken<'_>,
) -> Result<bool> {
    let QuadraticWorkspace {
        comparisons: [mut c0, mut c1, mut c2, mut c3, mut c4, ..],
        mut arithmetic,
    } = comparison(buffer, capacity);
    let ax = calculate(
        mul_rational,
        input.a,
        p.x.center(),
        &mut c0,
        &mut arithmetic,
        cancel,
    )?;
    let by = calculate(
        mul_rational,
        input.b,
        p.y.center(),
        &mut c1,
        &mut arithmetic,
        cancel,
    )?;
    let sum = calculate(add_rational, &ax, &by, &mut c2, &mut arithmetic, cancel)?;
    let residual = calculate(
        add_rational,
        &sum,
        input.c,
        &mut c3,
        &mut arithmetic,
        cancel,
    )?;
    if !zero(&residual) {
        return Ok(false);
    }
    let sx = product_sign(input.a.numerator().sign(), p.x.sign());
    let sy = product_sign(input.b.numerator().sign(), p.y.sign());
    if let Some(equal) = trivial_roots(sx, sy) {
        return Ok(equal);
    }
    let a2 = calculate(
        mul_rational,
        input.a,
        input.a,
        &mut c0,
        &mut arithmetic,
        cancel,
    )?;
    let b2 = calculate(
        mul_rational,
        input.b,
        input.b,
        &mut c1,
        &mut arithmetic,
        cancel,
    )?;
    let x2 = calculate(
        mul_rational,
        &a2,
        p.x.radicand().ok_or_else(invalid)?,
        &mut c2,
        &mut arithmetic,
        cancel,
    )?;
    let y2 = calculate(
        mul_rational,
        &b2,
        p.y.radicand().ok_or_else(invalid)?,
        &mut c3,
        &mut arithmetic,
        cancel,
    )?;
    Ok(zero(&calculate(
        sub_rational,
        &x2,
        &y2,
        &mut c4,
        &mut arithmetic,
        cancel,
    )?))
}

fn on_circle(
    p: PointInput<'_, '_, '_>,
    input: &RationalCircleInput<'_, '_, '_>,
    buffer: &mut [u32],
    capacity: &QuadraticComparisonCapacity,
    cancel: CancellationToken<'_>,
) -> Result<bool> {
    let QuadraticWorkspace {
        comparisons:
            [
                mut c0,
                mut c1,
                mut c2,
                mut c3,
                mut c4,
                mut c5,
                mut c6,
                mut c7,
                ..,
            ],
        mut arithmetic,
    } = comparison(buffer, capacity);
    let u = calculate(
        sub_rational,
        p.x.center(),
        input.h,
        &mut c0,
        &mut arithmetic,
        cancel,
    )?;
    let v = calculate(
        sub_rational,
        p.y.center(),
        input.k,
        &mut c1,
        &mut arithmetic,
        cancel,
    )?;
    let u2 = calculate(mul_rational, &u, &u, &mut c2, &mut arithmetic, cancel)?;
    let v2 = calculate(mul_rational, &v, &v, &mut c3, &mut arithmetic, cancel)?;
    let sum = calculate(add_rational, &u2, &v2, &mut c4, &mut arithmetic, cancel)?;
    // 无根的坐标不增加根内常数，也不制造带任意资格的零有理数。
    let sum = match p.x.radicand() {
        Some(b) => calculate(add_rational, &sum, b, &mut c5, &mut arithmetic, cancel)?,
        None => sum,
    };
    let sum = match p.y.radicand() {
        Some(d) => calculate(add_rational, &sum, d, &mut c6, &mut arithmetic, cancel)?,
        None => sum,
    };
    let residual = calculate(
        sub_rational,
        &sum,
        input.radius_squared,
        &mut c7,
        &mut arithmetic,
        cancel,
    )?;
    if !zero(&residual) {
        return Ok(false);
    }
    let sx = product_sign(u.numerator().sign(), p.x.sign());
    let sy = product_sign(v.numerator().sign(), p.y.sign());
    if let Some(equal) = trivial_roots(sx, sy) {
        return Ok(equal);
    }
    // 两根项的公共正因子 2 消去，只比较 u²b 和 v²d，不物化一般二次乘法。
    let x2 = calculate(
        mul_rational,
        &u2,
        p.x.radicand().ok_or_else(invalid)?,
        &mut c4,
        &mut arithmetic,
        cancel,
    )?;
    let y2 = calculate(
        mul_rational,
        &v2,
        p.y.radicand().ok_or_else(invalid)?,
        &mut c5,
        &mut arithmetic,
        cancel,
    )?;
    Ok(zero(&calculate(
        sub_rational,
        &x2,
        &y2,
        &mut c6,
        &mut arithmetic,
        cancel,
    )?))
}

fn trivial_roots(x: IntegerSign, y: IntegerSign) -> Option<bool> {
    match (x, y) {
        (IntegerSign::Zero, IntegerSign::Zero) => Some(true),
        (IntegerSign::Zero, _) | (_, IntegerSign::Zero) => Some(false),
        (IntegerSign::Positive, IntegerSign::Positive)
        | (IntegerSign::Negative, IntegerSign::Negative) => Some(false),
        _ => None,
    }
}

fn product_sign(x: IntegerSign, y: IntegerSign) -> IntegerSign {
    match (x, y) {
        (IntegerSign::Zero, _) | (_, IntegerSign::Zero) => IntegerSign::Zero,
        (IntegerSign::Positive, IntegerSign::Positive)
        | (IntegerSign::Negative, IntegerSign::Negative) => IntegerSign::Positive,
        _ => IntegerSign::Negative,
    }
}

fn zero(value: &RationalRef<'_, '_>) -> bool {
    matches!(value.numerator().sign(), IntegerSign::Zero)
}
fn invalid() -> Error {
    Error::new(ErrorCode::InternalInvariantViolation)
}
