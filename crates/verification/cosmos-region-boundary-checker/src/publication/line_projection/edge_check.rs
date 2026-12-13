use super::{equation::Equation, narrow, scalar::{Numbers, Scalar, Value, identical_value}};
use crate::error::{observe, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArcDirection, FragmentInputLimbs, PointInput, PrimitiveFragment, RationalCircleInput, linear_image_check};
use cosmos_numeric::{FieldArithmetic, FieldStorage, IntegerSign, QuadraticBranch, RationalRef, RationalSlot, same_rational};
use cosmos_region_boundary::window_clip::ClipRational;
use core::cmp::Ordering::{self, Equal, Greater, Less};

/// 从实际原边而非生产极值逻辑核验两个中间值。端点通过独立线性关系得到；
/// 驻点通过实际角域、中心、平方关系及两侧符号归属。窄资格退出时复用同一任意宽工作区。
pub(super) fn verify(
    input: &FragmentInputLimbs<'_>, claimed: [Value<'_>; 2], eq: &Equation<'_, '_>,
    w: usize, work: &mut [u32], numbers: &mut Numbers<'_, '_>,
) -> Result<()> {
    observe(numbers.cancel)?;
    if let Some(ok) = eq.narrow.and_then(|d| verify_narrow(input, claimed, d)) { return require(ok); }
    let cancel = numbers.cancel;
    let data = input.reborrow(numbers.words.as_mut_slice(), cancel)?;
    let view = data.view(numbers.words.as_mut_slice(), cancel)?;
    let actual = view.fragment();
    let points = match actual {
        PrimitiveFragment::Segment { endpoints, .. } | PrimitiveFragment::Arc { endpoints, .. } => endpoints,
    };
    let (values, work) = work.split_at_mut(FieldStorage::<4>::words([w; 4], 0)?);
    let FieldStorage { slots: [a, ar, b, br], .. } = FieldStorage::from_buffer(values, [w; 4], 0)?;
    let a = image(points[0], eq.direction, [a, ar], work, w, cancel)?;
    let b = image(points[1], eq.direction, [b, br], work, w, cancel)?;
    let order = numbers.cmp_refs(&a, &b)?;
    let [lo, hi] = if order == Greater { [&b, &a] } else { [&a, &b] };
    if let PrimitiveFragment::Arc { circle, direction, .. } = actual {
        let included = membership(points, [&a, &b], order, circle, direction, eq, work, w, numbers)?;
        let FieldStorage { slots: [m, variance, mut p, mut q, mut delta, mut squared], mut arithmetic } =
            FieldStorage::from_buffer(work, [w; 6], w)?;
        let mut ops = FieldArithmetic { workspace: &mut arithmetic, cancel };
        let m = inner_product([circle.h, circle.k], eq.direction, m, &mut p, &mut q, &mut ops)?;
        let variance = ops.mul(&eq.norm2, circle.radius_squared, variance)?;
        for (((value, endpoint), stationary), branch) in claimed.into_iter().zip([lo, hi]).zip(included)
            .zip([QuadraticBranch::Negative, QuadraticBranch::Positive])
        {
            if stationary {
                let value = numbers.scalar(value)?;
                value.quadratic(numbers)?;
                let valid = if let Some((sign, root)) = &value.radical {
                    *sign as u8 == branch as u8
                        && same_rational(&value.center, &m, cancel)?
                        && same_rational(root, &variance, cancel)?
                } else {
                    let d = ops.sub(&value.center, &m, delta.reborrow())?;
                    let sign = match branch { QuadraticBranch::Negative => IntegerSign::Negative, QuadraticBranch::Positive => IntegerSign::Positive };
                    d.numerator().sign() as u8 == sign as u8
                        && same_rational(&ops.mul(&d, &d, squared.reborrow())?, &variance, cancel)?
                };
                require(valid)?;
            } else {
                require(identical_value(value, endpoint.input(), cancel)?)?;
            }
        }
    } else {
        require(identical_value(claimed[0], lo.input(), cancel)? && identical_value(claimed[1], hi.input(), cancel)?)?;
    }
    Ok(())
}

/// 从原始点按加权根项的平方与交叉项恢复线性像，左右两端必须分别命中。
pub(super) fn verify_point(
    [x, y]: [Value<'_>; 2], claimed: [Value<'_>; 2], eq: &Equation<'_, '_>,
    w: usize, work: &mut [u32], numbers: &mut Numbers<'_, '_>,
) -> Result<()> {
    let cancel = numbers.cancel;
    let (x, y) = (numbers.scalar(x)?, numbers.scalar(y)?);
    let (x, y) = (x.quadratic(numbers)?, y.quadratic(numbers)?);
    let (values, work) = work.split_at_mut(FieldStorage::<2>::words([w; 2], 0)?);
    let out = FieldStorage::from_buffer(values, [w; 2], 0)?.slots;
    let s = image(PointInput { x: &x, y: &y }, eq.direction, out, work, w, cancel)?;
    require(identical_value(claimed[0], s.input(), cancel)? && identical_value(claimed[1], s.input(), cancel)?)
}

fn verify_narrow(input: &FragmentInputLimbs<'_>, claimed: [Value<'_>; 2], [dx, dy]: [i128; 2]) -> Option<bool> {
    let point = |[x, y]: [Value<'_>; 2]| {
        (x.radical.is_none() && y.radical.is_none()).then_some([narrow::integer(x.center)?, narrow::integer(y.center)?])
    };
    let [[x, y], [u, v]] = [point(input.endpoints[0])?, point(input.endpoints[1])?];
    let weighted = |x: i128, y: i128| dx.checked_mul(x)?.checked_add(dy.checked_mul(y)?);
    // 保持首点值和实际终点减首点的位移约束。位移符号决定极值端点所属。
    let base = weighted(x, y)?;
    let displacement = weighted(u.checked_sub(x)?, v.checked_sub(y)?)?;
    let second = base.checked_add(displacement)?;
    let refs = if displacement < 0 { [second, base] } else { [base, second] };
    let [lo, hi] = [narrow::coordinate(claimed[0])?, narrow::coordinate(claimed[1])?];
    let matches_endpoint = |v: ClipRational, root_free, p| {
        let [n, d] = v.parts();
        root_free && d == 1 && i128::from(n) == p
    };
    let Some(direction) = input.arc_direction else {
        return Some(matches_endpoint(lo.center, lo.radical.is_none(), refs[0])
            && matches_endpoint(hi.center, hi.radical.is_none(), refs[1]));
    };
    let [h, k, rho] = input.coefficients;
    let [h, k] = [narrow::integer(h)?, narrow::integer(k)?];
    let m = weighted(h, k)?;
    let sector = |x: i128, y: i128| {
        let [x, y] = [x.checked_sub(h)?, y.checked_sub(k)?];
        let side = dx.checked_mul(y)?.checked_sub(dy.checked_mul(x)?)?;
        Some((side.cmp(&0), weighted(x, y)?.cmp(&0)))
    };
    let included = angle_members([sector(x, y)?, sector(u, v)?], displacement.cmp(&0).reverse(), direction);
    let variance = narrow::rational(rho)?.mul(ClipRational::new(weighted(dx, dy)?, 1)?)?;
    let center = ClipRational::new(m, 1)?;
    for (i, (value, want)) in [lo, hi].into_iter().zip([Less, Greater]).enumerate() {
        let matches = if !included[i] {
            matches_endpoint(value.center, value.radical.is_none(), refs[i])
        } else if let Some((branch, root)) = value.radical {
            let sign = if matches!(branch, QuadraticBranch::Negative) { Less } else { Greater };
            sign == want && value.center == center && root == variance && root.square_root().is_none()
        } else {
            let offset = value.center.sub(center)?;
            offset.cmp(&ClipRational::ZERO) == want && offset.square()? == variance
        };
        if !matches { return Some(false); }
    }
    Some(true)
}

fn membership(
    points: [PointInput<'_, '_, '_>; 2], image_along: [&Scalar<'_>; 2], order: Ordering,
    circle: RationalCircleInput<'_, '_, '_>, direction: ArcDirection, eq: &Equation<'_, '_>,
    work: &mut [u32], w: usize, numbers: &mut Numbers<'_, '_>,
) -> Result<[bool; 2]> {
    let cancel = numbers.cancel;
    let [dx, dy] = eq.direction;
    let minus_y = dy.negated(cancel)?;
    let normal = [&minus_y, dx];
    let center = [circle.h, circle.k];
    let (stable, work) = work.split_at_mut(FieldStorage::<6>::words([w; 6], 0)?);
    let FieldStorage { slots: [axis, perpendicular, mut p, mut q, mut out, mut root], .. } =
        FieldStorage::from_buffer(stable, [w; 6], 0)?;
    let FieldStorage { mut arithmetic, .. } = FieldStorage::from_buffer(work, [], w)?;
    let mut ops = FieldArithmetic { workspace: &mut arithmetic, cancel };
    let axis = Scalar { center: inner_product(center, eq.direction, axis, &mut p, &mut q, &mut ops)?, radical: None };
    let perpendicular = Scalar { center: inner_product(center, normal, perpendicular, &mut p, &mut q, &mut ops)?, radical: None };
    let mut sides = [(Equal, Equal); 2];
    for i in 0..2 {
        let value = image(points[i], normal, [out.reborrow(), root.reborrow()], work, w, cancel)?;
        sides[i] = (numbers.cmp_refs(&value, &perpendicular)?, numbers.cmp_refs(image_along[i], &axis)?);
    }
    Ok(angle_members(sides, order, direction))
}

fn image<'o>(
    point: PointInput<'_, '_, '_>, vector: [&RationalRef<'_, '_>; 2], output: [RationalSlot<'o>; 2],
    work: &mut [u32], w: usize, cancel: CancellationToken<'_>,
) -> Result<Scalar<'o>> {
    Ok(linear_image_check(point, vector, output, &mut FieldStorage::from_buffer(work, [w; 10], w)?, cancel)?.into())
}

fn inner_product<'o>(
    [a, b]: [&RationalRef<'_, '_>; 2], [x, y]: [&RationalRef<'_, '_>; 2],
    out: RationalSlot<'o>, p: &mut RationalSlot<'_>, q: &mut RationalSlot<'_>,
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<RationalRef<'o, 'o>> {
    let first = ops.mul(x, a, p.reborrow())?;
    let second = ops.mul(y, b, q.reborrow())?;
    ops.add(&first, &second, out)
}

/// 以 +d 为切口量角。两个开半圆内分别按余弦反序或正序排列。
fn angle_members(mut sides: [(Ordering, Ordering); 2], mut along: Ordering, direction: ArcDirection) -> [bool; 2] {
    if matches!(direction, ArcDirection::Clockwise) {
        along = along.reverse();
        sides.swap(0, 1);
    }
    let [a, b] = sides.map(|(normal, axial)| match normal {
        Greater => 1,
        Less => 3,
        Equal if axial == Greater => 0,
        Equal => 2,
    });
    let order = a.cmp(&b).then(if a == 1 { along.reverse() } else { along });
    let includes = |k| match order {
        Less => a <= k && k <= b,
        _ => a <= k || k <= b,
    };
    [includes(2), includes(0)]
}
