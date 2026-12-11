use super::{
    geometry::{Geometry, carrier, coordinate, rational},
    projection::Projection,
    rational_work::Scratch,
    storage::ProbeEdgeSlot,
    window::{Rectangle, rectangle},
};
use crate::{
    PrimitiveFragment, RationalCircleInput, RationalLineInput,
    overlap_preflight::{invalid, observe},
    rational_steps::put,
    storage::slots,
};
use cosmos_foundation::Result;
use cosmos_numeric::{
    IntegerSign, RationalRef, RationalSlot, RationalWorkspace, add_rational, mul_rational,
    sub_rational,
};
use core::cmp::Ordering::{Greater, Less};

/// @brief 每轮从同一精确最左点重建严格矩形，直到每条其他分量子边被排除。
/// J_n 是本轮 Y 投影候选数，时间随树查询和 J_n 次固定规模精确判定增长。
/// 精度依 0、1、2、4、… 及末级许可增长，最大位数受外层容量约束。
/// 未决会收紧；达到精化许可仍未隔离时返回 None。算术和容量错误原样返回。
/// 临时矩形在下一轮重用原槽。
pub(super) fn choose(
    component: usize,
    vertex: usize,
    limit: u64,
    projection: &Projection<'_>,
    geom: &mut Geometry<'_, '_>,
    scratch: &mut Scratch<'_, '_>,
) -> Result<Option<u64>> {
    let mut precision = 0;
    loop {
        observe(geom.cancel)?;
        let (trial, rest) = scratch.values.split_at_mut(10 * scratch.words);
        let mut work = Scratch {
            values: rest,
            naturals: scratch.naturals,
            operations: crate::storage::reborrow(&mut scratch.operations),
            words: scratch.words,
            cancel: scratch.cancel,
        };
        let envelope = rectangle(
            geom.skeleton,
            vertex,
            precision,
            slots::<5>(trial, work.words),
            &mut work,
        )?;
        let mut isolated = true;
        projection.visit(
            geom,
            &envelope.y[0],
            &envelope.y[1],
            |edge, bounds, geom| {
                if !isolated {
                    return Ok(());
                }
                let half = geom.skeleton.half_edge(2 * edge).ok_or_else(invalid)?;
                if geom
                    .skeleton
                    .component_of_vertex(half.endpoints[0])
                    .ok_or_else(invalid)?
                    != component
                {
                    isolated = separated(&envelope, half.atom, bounds, geom, &mut work)?;
                }
                Ok(())
            },
        )?;
        if isolated {
            return Ok(Some(precision));
        }
        if precision == limit {
            return Ok(None);
        }
        precision = precision.saturating_mul(2).max(1).min(limit);
    }
}

/// 对实际闭片段使用闭投影、分弧的半平面及连续载体方程严格分离。
/// 若矩形收缩至不在片段上的 P，至少有一项在 P 严格成立：
/// 或者不在闭横/纵投影及半面，或者载体方程非零。故精确算术下能收敛。
/// 当前方法可能比四边实际求交更保守，成功的每项分离都排除端点和相切。
fn separated(
    rect: &Rectangle<'_>,
    atom: usize,
    bounds: ProbeEdgeSlot,
    geom: &mut Geometry<'_, '_>,
    scratch: &mut Scratch<'_, '_>,
) -> Result<bool> {
    let [left, right] = bounds.x;
    if geom.compare(
        coordinate(geom.skeleton, left, 0)?.radical()?,
        rational(&rect.x[1]),
    )? == Greater
        || geom.compare(
            coordinate(geom.skeleton, right, 0)?.radical()?,
            rational(&rect.x[0]),
        )? == Less
    {
        return Ok(true);
    }
    match carrier(geom.skeleton, atom)? {
        PrimitiveFragment::Segment { line, .. } => separate_line(line, rect, scratch),
        PrimitiveFragment::Arc { circle, .. } => {
            let cut = if bounds.upper_arc {
                &rect.y[1]
            } else {
                &rect.y[0]
            };
            let side = geom.compare(rational(cut), rational(circle.k))?;
            if (bounds.upper_arc && side == Less) || (!bounds.upper_arc && side == Greater) {
                return Ok(true);
            }
            separate_circle(circle, rect, geom, scratch)
        }
    }
}

fn separate_line(
    line: RationalLineInput<'_, '_, '_>,
    rect: &Rectangle<'_>,
    scratch: &mut Scratch<'_, '_>,
) -> Result<bool> {
    // 轴对齐闭矩形上的仿射最小、最大值在对应角点取得。
    let xi = usize::from(matches!(line.a.numerator().sign(), IntegerSign::Negative));
    let yi = usize::from(matches!(line.b.numerator().sign(), IntegerSign::Negative));
    let lo = line_sign(line, &rect.x[xi], &rect.y[yi], scratch)?;
    if matches!(lo, IntegerSign::Positive) {
        return Ok(true);
    }
    Ok(matches!(
        line_sign(line, &rect.x[1 - xi], &rect.y[1 - yi], scratch)?,
        IntegerSign::Negative
    ))
}

fn line_sign(
    line: RationalLineInput<'_, '_, '_>,
    x: &RationalRef<'_, '_>,
    y: &RationalRef<'_, '_>,
    scratch: &mut Scratch<'_, '_>,
) -> Result<IntegerSign> {
    let [ax, by, sum, total] = slots::<4>(scratch.values, scratch.words);
    let (op, cancel) = (&mut scratch.operations, scratch.cancel);
    let ax = put(mul_rational, line.a, x, ax, op, cancel)?;
    let by = put(mul_rational, line.b, y, by, op, cancel)?;
    let sum = put(add_rational, &ax, &by, sum, op, cancel)?;
    Ok(put(add_rational, &sum, line.c, total, op, cancel)?
        .numerator()
        .sign())
}

fn separate_circle(
    circle: RationalCircleInput<'_, '_, '_>,
    rect: &Rectangle<'_>,
    geom: &mut Geometry<'_, '_>,
    scratch: &mut Scratch<'_, '_>,
) -> Result<bool> {
    let [x0, x1, y0, y1, mut tmp, mut total] = slots::<6>(scratch.values, scratch.words);
    let (op, token) = (&mut scratch.operations, scratch.cancel);
    let x0 = square_difference(circle.h, &rect.x[0], reborrow(&mut tmp), x0, op, token)?;
    let x1 = square_difference(circle.h, &rect.x[1], reborrow(&mut tmp), x1, op, token)?;
    let y0 = square_difference(circle.k, &rect.y[0], reborrow(&mut tmp), y0, op, token)?;
    let y1 = square_difference(circle.k, &rect.y[1], reborrow(&mut tmp), y1, op, token)?;
    let [xmin, xmax] = order(&x0, &x1, geom)?;
    let [ymin, ymax] = order(&y0, &y1, geom)?;
    let maximum = put(add_rational, xmax, ymax, reborrow(&mut total), op, token)?;
    if geom.compare(rational(&maximum), rational(circle.radius_squared))? == Less {
        return Ok(true);
    }
    let zero = super::rational_work::integer(0, tmp, op, token)?;
    let min_x = if includes(&rect.x, circle.h, geom)? {
        &zero
    } else {
        xmin
    };
    let min_y = if includes(&rect.y, circle.k, geom)? {
        &zero
    } else {
        ymin
    };
    let minimum = put(add_rational, min_x, min_y, total, op, token)?;
    Ok(geom.compare(rational(&minimum), rational(circle.radius_squared))? == Greater)
}

fn square_difference<'o>(
    center: &RationalRef<'_, '_>,
    value: &RationalRef<'_, '_>,
    tmp: RationalSlot<'_>,
    output: RationalSlot<'o>,
    operations: &mut RationalWorkspace<'_>,
    cancel: cosmos_foundation::CancellationToken<'_>,
) -> Result<RationalRef<'o, 'o>> {
    let delta = put(sub_rational, value, center, tmp, operations, cancel)?;
    put(mul_rational, &delta, &delta, output, operations, cancel)
}

fn order<'s>(
    a: &'s RationalRef<'s, 's>,
    b: &'s RationalRef<'s, 's>,
    geom: &mut Geometry<'_, '_>,
) -> Result<[&'s RationalRef<'s, 's>; 2]> {
    Ok(if geom.compare(rational(a), rational(b))? == Greater {
        [b, a]
    } else {
        [a, b]
    })
}

fn includes(
    bounds: &[RationalRef<'_, '_>; 2],
    target: &RationalRef<'_, '_>,
    geom: &mut Geometry<'_, '_>,
) -> Result<bool> {
    Ok(
        geom.compare(rational(&bounds[0]), rational(target))? != Greater
            && geom.compare(rational(&bounds[1]), rational(target))? != Less,
    )
}

fn reborrow<'s>(slot: &'s mut RationalSlot<'_>) -> RationalSlot<'s> {
    RationalSlot {
        numerator: slot.numerator,
        denominator: slot.denominator,
    }
}
