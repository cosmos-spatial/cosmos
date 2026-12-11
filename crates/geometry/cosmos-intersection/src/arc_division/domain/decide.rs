//! 实际源、低次覆盖与 AJ 的单点完整判定。

use super::super::{ArcMidpoint, arc, arc_midpoint, invariant, verify_arc_ratio_point};
use super::{
    ArcDomainPlan, ArcDomainWorkspace, ArcRatioDomain,
    circle_pairs::visit_circle_pairs,
    cover::visit_source_axes,
    orbit,
    plan::{Position, fields, position, take},
    rational_turn,
    root_order::RootOrder,
    source_product::exponents,
    trial::{candidate, view_trial},
};
use crate::{
    PointInput, QualifiedFragment, overlap_preflight::observe, point_interpolation::copy_point,
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{FieldStorage, RationalRef, RationalSlot};
use cosmos_polynomial::{
    Polynomial, Roots, Workspace, check_low_degree_coverage, low_degree_candidates,
    low_degree_words,
};

/// 判定实际已检圆弧的单个既约比例点能否表示，并在域内时返回精确值。
/// 端点直接复制，中点走 AI。其余可先用给定试点快速走 AJ。未命中就生成源绑定的
/// 两轴覆盖，独立核对低次覆盖，再核全部可能的圆上匹配及所指定的绕行。
/// 错误试点只触发一般路径，不证明域外。取消、素数窗口预算、非法输入、短区及
/// 回核错误均原传。调用方提供已初始化独占存储。无需用户提交完整度标记或多项式。
/// @complexity 覆盖 O(b) 系数更新，代数阶段沿低次计划，配对 O(n_y log n_y+n_x log(n_y+1))。
pub fn decide_arc_ratio_domain<'o>(
    source: QualifiedFragment<'_, '_, '_>,
    ratio: &RationalRef<'_, '_>,
    guess: Option<PointInput<'_, '_, '_>>,
    output: [[RationalSlot<'o>; 2]; 2],
    work: ArcDomainWorkspace<'_>,
    plan: &ArcDomainPlan<'_>,
    cancel: CancellationToken<'_>,
) -> Result<ArcRatioDomain<'o>> {
    observe(cancel)?;
    let input = arc(source)?;
    let width = plan.field_width;
    let ArcDomainWorkspace {
        fields: mut field_buffer,
        comparison,
        coefficients,
        low_degree,
        order,
        mut turns,
    } = work;
    match position(ratio, cancel)? {
        Position::Start => {
            return Ok(ArcRatioDomain::InDomain(copy_point(
                input.endpoints[0],
                output,
                cancel,
            )?));
        }
        Position::End => {
            return Ok(ArcRatioDomain::InDomain(copy_point(
                input.endpoints[1],
                output,
                cancel,
            )?));
        }
        Position::Half => {
            let mut build = FieldStorage::from_buffer(
                take(&mut field_buffer, fields::<93>(width)?)?,
                [width; 93],
                width,
            )?;
            let mut check = FieldStorage::from_buffer(field_buffer, [width; 96], width)?;
            return Ok(
                match arc_midpoint(
                    source,
                    output,
                    &mut build,
                    &mut check,
                    (comparison, plan.comparison),
                    cancel,
                )? {
                    ArcMidpoint::InDomain(point) => ArcRatioDomain::InDomain(point),
                    ArcMidpoint::OutsideDomain => ArcRatioDomain::OutsideDomain,
                },
            );
        }
        Position::General => (),
    }
    if let Some(guess) = guess {
        let mut aj = FieldStorage::from_buffer(field_buffer, [width; 144], width)?;
        if verify_arc_ratio_point(
            source,
            guess,
            ratio,
            &mut aj,
            reborrow_counts(&mut turns),
            (comparison, plan.comparison),
            cancel,
        )? {
            return Ok(ArcRatioDomain::InDomain(copy_point(guess, output, cancel)?));
        }
    }
    let mut probe = FieldStorage::from_buffer(field_buffer, [width; 4], width)?;
    if let Some(h) = rational_turn::classify(&input, &mut probe, cancel)? {
        if !rational_turn::admitted(h, ratio) {
            return Ok(ArcRatioDomain::OutsideDomain);
        }
        return Ok(ArcRatioDomain::InDomain(rational_turn::construct(
            source,
            &input,
            h,
            ratio,
            field_buffer,
            width,
            (comparison, plan.comparison),
            turns,
            output,
            cancel,
        )?));
    }
    let multiplier = orbit::multiplier(&input, &mut probe, cancel)?;
    let exponent = exponents(ratio, cancel)?;
    let n = orbit::coefficient_count(exponent.b, multiplier)?;
    let mut h = Polynomial::new(coefficients, n, plan.coefficient_width, cancel)?;
    let mut origin = FieldStorage::from_buffer(field_buffer, [width; 141], width)?;

    let mut low = low_degree;
    let span = low_degree_words(n, plan.polynomial_width)?;
    let mut polynomial = Workspace::new(
        take(&mut low, Workspace::words(plan.polynomial_work_width)?)?,
        plan.polynomial_width,
        plan.polynomial_work_width,
        cancel,
    )?;
    let producer = take(&mut low, span)?;
    let mut axes = [None, None];
    if visit_source_axes(
        source,
        &exponent,
        &mut h,
        None,
        &mut origin,
        true,
        cancel,
        |axis, h| {
            let actual = low_degree_words(h.len(cancel)?, plan.polynomial_width)?;
            let checked = checked_roots(
                h,
                producer,
                take(&mut low, actual)?,
                plan.prime_limit,
                &mut polynomial,
            )?;
            if checked.is_empty() {
                return Ok(true);
            }
            axes[axis] = Some(checked);
            Ok(false)
        },
    )? {
        return Ok(ArcRatioDomain::OutsideDomain);
    }
    let [Some(xs), Some(ys)] = axes else {
        return Err(invariant());
    };

    let pair = take(&mut field_buffer, fields::<6>(width)?)?;
    let trial = take(&mut field_buffer, fields::<6>(width)?)?;
    let mut pair = FieldStorage::from_buffer(pair, [width; 6], width)?;
    let mut trial = FieldStorage::from_buffer(trial, [width; 6], width)?;
    let mut aj = FieldStorage::from_buffer(field_buffer, [width; 144], width)?;
    let mut order_check = RootOrder {
        buffer: comparison,
        capacity: plan.comparison,
        cancel,
    };
    let mut output = Some(output);
    let mut point = None;
    visit_circle_pairs(
        &xs,
        &ys,
        input.circle.radius_squared,
        order,
        &mut pair,
        &mut order_check,
        |x, y, check| {
            let Some(trial_point) = candidate(
                x,
                y,
                input.circle,
                &mut trial.slots,
                &mut trial.arithmetic,
                cancel,
            )?
            else {
                return Ok(false);
            };
            let [x, y] = view_trial(&trial_point, &mut trial.arithmetic, cancel)?;
            let view = PointInput { x: &x, y: &y };
            if verify_arc_ratio_point(
                source,
                view,
                ratio,
                &mut aj,
                reborrow_counts(&mut turns),
                (check.buffer, check.capacity),
                cancel,
            )? {
                point = Some(copy_point(
                    view,
                    output.take().expect("接受候选即终止搜索"),
                    cancel,
                )?);
                return Ok(true);
            }
            Ok(false)
        },
    )?;
    Ok(match point {
        Some(p) => ArcRatioDomain::InDomain(p),
        None => ArcRatioDomain::OutsideDomain,
    })
}

fn checked_roots<'a>(
    source: &Polynomial<'_>,
    work: &mut [u32],
    check: &'a mut [u32],
    prime_limit: u32,
    workspace: &mut Workspace<'_, '_>,
) -> Result<Roots<'a>> {
    let produced = low_degree_candidates(source, prime_limit, work, workspace)?;
    check_low_degree_coverage(source, produced.coverage(), prime_limit, check, workspace)
}

fn reborrow_counts<'s>(turns: &'s mut [&mut [u32]; 2]) -> [&'s mut [u32]; 2] {
    turns.each_mut().map(|x| &mut **x)
}
