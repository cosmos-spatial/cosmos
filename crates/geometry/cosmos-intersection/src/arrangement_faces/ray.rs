use super::{
    geometry::{Geometry, carrier, coordinate, rational},
    projection::Projection,
    rational_work::{Scratch, copy},
    result::FaceProbeHit,
    roots::Roots,
    storage::ProbeEdgeSlot,
};
use crate::{PrimitiveFragment, overlap_preflight::invalid, rational_steps::put, storage::slots};
use cosmos_foundation::Result;
use cosmos_numeric::{
    IntegerSign, QuadraticBranch, RationalRef, RationalSlot, add_rational, div_rational,
    mul_rational, sub_rational,
};
use core::cmp::Ordering::{Equal, Greater, Less};

#[derive(Clone, Copy)]
struct Hit {
    edge: usize,
    branch: Option<QuadraticBranch>,
}

/// @brief 查询起点以西的完整实际开边候选并选出最大横坐标。
/// @pre 起点处在该分量自身外部周期的真实面，且纵坐标避开全批坏高度。
/// Y 投影树保守覆盖候选，根必须落在实际子边上。二次域不同的值直接精确比较。
/// 两条实际开边同点与输入嵌入前件冲突，等值不能用索引裁决。
/// J 为投影候选数，固定规模精确算术 O(J) 次，幅值为常数数量的预备槽。
pub(super) fn first<'o>(
    component: usize,
    start: &[RationalRef<'_, '_>; 2],
    projection: &Projection<'_>,
    output: [RationalSlot<'o>; 2],
    geom: &mut Geometry<'_, '_>,
    scratch: &mut Scratch<'_, '_>,
) -> Result<Option<FaceProbeHit<'o>>> {
    let [west, y] = start;
    let (temporary, rest) = scratch.values.split_at_mut(4 * scratch.words);
    let mut work = Scratch {
        values: rest,
        naturals: scratch.naturals,
        operations: crate::storage::reborrow(&mut scratch.operations),
        words: scratch.words,
        cancel: scratch.cancel,
    };
    let mut best: Option<Hit> = None;
    projection.visit(geom, y, y, |edge, bounds, geom| {
        let half = geom.skeleton.half_edge(2 * edge).ok_or_else(invalid)?;
        if geom
            .skeleton
            .component_of_vertex(half.endpoints[0])
            .ok_or_else(invalid)?
            == component
        {
            return Ok(());
        }
        let [lo, hi] = bounds.x;
        let lo = coordinate(geom.skeleton, lo, 0)?.radical()?;
        if geom.compare(lo, rational(west))? != Less {
            return Ok(());
        }
        let primitive = carrier(geom.skeleton, half.atom)?;
        if wrong_half(primitive, bounds, y, geom)? {
            return Ok(());
        }
        let hi = coordinate(geom.skeleton, hi, 0)?.radical()?;
        let [candidate_output, previous_output] = slots::<2>(temporary, work.words);
        let candidate = roots(primitive, y, candidate_output, &mut work)?;
        for &branch in candidate.branches() {
            let x = candidate.x(branch)?;
            if geom.compare(x, rational(west))? != Less
                || geom.compare(x, lo)? == Less
                || geom.compare(x, hi)? == Greater
            {
                continue;
            }
            if let Some(old) = best {
                let old_half = geom.skeleton.half_edge(2 * old.edge).ok_or_else(invalid)?;
                let previous = roots(
                    carrier(geom.skeleton, old_half.atom)?,
                    y,
                    RationalSlot {
                        numerator: &mut *previous_output.numerator,
                        denominator: &mut *previous_output.denominator,
                    },
                    &mut work,
                )?;
                match geom.compare(x, previous.x(old.branch)?)? {
                    Less => continue,
                    Equal => return Err(invalid()),
                    Greater => (),
                }
            }
            best = Some(Hit { edge, branch });
        }
        Ok(())
    })?;
    best.map(|hit| evidence(hit, component, y, output, geom, &mut work))
        .transpose()
}

fn wrong_half(
    fragment: PrimitiveFragment<'_, '_, '_>,
    bounds: ProbeEdgeSlot,
    y: &RationalRef<'_, '_>,
    geom: &mut Geometry<'_, '_>,
) -> Result<bool> {
    if let PrimitiveFragment::Arc { circle, .. } = fragment {
        let order = geom.compare(rational(y), rational(circle.k))?;
        return Ok(if bounds.upper_arc {
            order == Less
        } else {
            order == Greater
        });
    }
    Ok(false)
}

fn roots<'a, 'o>(
    fragment: PrimitiveFragment<'a, 'a, 'a>,
    y: &RationalRef<'_, '_>,
    output: RationalSlot<'o>,
    scratch: &mut Scratch<'_, '_>,
) -> Result<Roots<'a, 'o>> {
    let [temp, next, adj] = slots::<3>(scratch.values, scratch.words);
    let (op, cancel) = (&mut scratch.operations, scratch.cancel);
    match fragment {
        PrimitiveFragment::Segment { line, .. } => {
            if matches!(line.a.numerator().sign(), IntegerSign::Zero) {
                return Ok(Roots::Empty);
            }
            let by = put(mul_rational, line.b, y, temp, op, cancel)?;
            let sum = put(add_rational, &by, line.c, next, op, cancel)?;
            let neg = copy(&sum, true, adj, op, cancel)?;
            Ok(Roots::Line(put(
                div_rational,
                &neg,
                line.a,
                output,
                op,
                cancel,
            )?))
        }
        PrimitiveFragment::Arc { circle, .. } => {
            let d = put(sub_rational, y, circle.k, temp, op, cancel)?;
            let square = put(mul_rational, &d, &d, next, op, cancel)?;
            let delta = put(
                sub_rational,
                circle.radius_squared,
                &square,
                output,
                op,
                cancel,
            )?;
            match delta.numerator().sign() {
                IntegerSign::Negative => Ok(Roots::Empty),
                IntegerSign::Zero => Err(invalid()),
                IntegerSign::Positive => Ok(Roots::Circle(circle.h, delta)),
            }
        }
    }
}

fn evidence<'o>(
    hit: Hit,
    component: usize,
    y: &RationalRef<'_, '_>,
    [center, root]: [RationalSlot<'o>; 2],
    geom: &mut Geometry<'_, '_>,
    scratch: &mut Scratch<'_, '_>,
) -> Result<FaceProbeHit<'o>> {
    let forward = 2 * hit.edge;
    let half = geom.skeleton.half_edge(forward).ok_or_else(invalid)?;
    let [a, b] = half.endpoints;
    let target_component = geom.skeleton.component_of_vertex(a).ok_or_else(invalid)?;
    let from_x = geom.skeleton.components()[component].leftmost_vertex;
    let to_x = geom.skeleton.components()[target_component].leftmost_vertex;
    if geom.order_vertices(to_x, from_x, 0)? != Less {
        return Err(invalid());
    }
    // 从命中点指回起点为东向。逆时针圆切向的纵分量为 x−h，
    // 直线正向的纵分量以两端点纵差判别。两种情况均以负号到达正向左侧。
    let arrives_left = match hit.branch {
        Some(branch) => matches!(branch, QuadraticBranch::Negative),
        None => match geom.order_vertices(a, b, 1)? {
            Greater => true,
            Less => false,
            Equal => return Err(invalid()),
        },
    };
    let (arrival_half, target_cycle) = if arrives_left {
        (forward, half.left_cycle)
    } else {
        (half.twin, half.right_cycle)
    };
    let (center, root) = match hit.branch {
        Some(branch) => {
            let Roots::Circle(h, delta) =
                roots(carrier(geom.skeleton, half.atom)?, y, root, scratch)?
            else {
                return Err(invalid());
            };
            let center = copy(h, false, center, &mut scratch.operations, scratch.cancel)?;
            (center, Some((branch, delta)))
        }
        None => {
            let Roots::Line(x) = roots(carrier(geom.skeleton, half.atom)?, y, center, scratch)?
            else {
                return Err(invalid());
            };
            (x, None)
        }
    };
    Ok(FaceProbeHit {
        arrival_half,
        target_component,
        target_cycle,
        center,
        root,
    })
}
