//! 有理直线与有理圆的零、一或两个候选；几何实现由同参数根形成两坐标。
use crate::{
    CandidatePoints, LineCircleCapacity, LineCircleInput,
    candidate_kind::CandidateKind,
    construction::point,
    rational_steps::{calculate, constant, root},
    storage::{chunks, slots, work},
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::{IntegerSign, RationalRef, RationalSlot, add_rational, div_rational, mul_rational, sub_rational};

/// 构造 Ax+By+C=0 与圆 (h,k,ρ) 的全部不同精确交点，无端点/方向区间筛选。
/// 输入为同一坐标合同的规范有理值，(A,B)≠(0,0)、ρ>0，全部分量位长≤H。
/// 先取消，再检查载体、H 及两缓冲完整初始化长度，之后才写入私有存储。
/// 缓冲相互独占且与全部活输入分离，长度按 line_circle_capacity 预备。
/// 非法前件/短缓冲为 InternalInvariantViolation，算术/取消错误原传；Err 无部分结果。
/// Δ<0 成功空集，Δ=0 只造一次；Δ>0 依 σ=−1,+1 构造，两个坐标共用同一 σ。
/// 完全平方准确退化为有理坐标，零方向分量保持常坐标，不吸附或折线化。
/// 成功只借独立输出，可立即释放输入/容量/工作区；失败槽可脏，结束路径后复用。
/// 固定次数有理算术，H 为输入分量位数，保守时间 O(H³)、工作/输出 O(H) 位。
/// 无分配、unsafe、第三方几何依赖或隐式线程；同一区一次只供一调用独占。
pub fn line_circle_candidates<'o>(
    input: LineCircleInput<'_, '_, '_>,
    workspace: &mut [u32],
    output: &'o mut [u32],
    capacity: &LineCircleCapacity,
    cancel: CancellationToken<'_>,
) -> Result<CandidatePoints<'o>> {
    if cancel.is_cancelled() {
        return Err(Error::new(ErrorCode::Cancelled));
    }
    preflight(&input, workspace, output, capacity)?;
    let c = capacity.component_capacity().limb_capacity();
    let (construction, arithmetic) = workspace.split_at_mut(c * 26);
    let [
        mut g0,
        mut g1,
        mut g2,
        mut g3,
        mut g4,
        mut g5,
        mut g6,
        mut g7,
        mut g8,
        mut g9,
        mut g10,
        mut g11,
        mut g12,
    ] = slots::<13>(construction, c);
    let mut arithmetic = work(chunks::<8>(arithmetic, capacity.arithmetic_capacity().limb_capacity()));
    let [o0, o1, o2, o3, o4, o5, o6, o7] = slots::<8>(output, c);
    // 六个单字常量输出和形成常量的局部字另随控制计量，不暗藏堆存储。
    let (mut zn, mut zd, mut tn, mut td, mut fn_, mut fd) = ([0; 1], [0; 1], [0; 1], [0; 1], [0; 1], [0; 1]);
    let zero = constant(
        0,
        RationalSlot {
            numerator: &mut zn,
            denominator: &mut zd,
        },
        &mut arithmetic,
        cancel,
    )?;
    let two = constant(
        2,
        RationalSlot {
            numerator: &mut tn,
            denominator: &mut td,
        },
        &mut arithmetic,
        cancel,
    )?;
    let four = constant(
        4,
        RationalSlot {
            numerator: &mut fn_,
            denominator: &mut fd,
        },
        &mut arithmetic,
        cancel,
    )?;
    let LineCircleInput {
        a,
        b,
        c,
        h,
        k,
        radius_squared: rho,
    } = input;
    let (ux, uy) = if !matches!(a.numerator().sign(), IntegerSign::Zero) {
        let quotient = calculate(div_rational, c, a, &mut g10, &mut arithmetic, cancel)?;
        (
            calculate(sub_rational, &zero, &quotient, &mut g0, &mut arithmetic, cancel)?,
            calculate(add_rational, &zero, &zero, &mut g1, &mut arithmetic, cancel)?,
        )
    } else {
        let quotient = calculate(div_rational, c, b, &mut g10, &mut arithmetic, cancel)?;
        (
            calculate(add_rational, &zero, &zero, &mut g0, &mut arithmetic, cancel)?,
            calculate(sub_rational, &zero, &quotient, &mut g1, &mut arithmetic, cancel)?,
        )
    };
    let dx = calculate(sub_rational, &ux, h, &mut g2, &mut arithmetic, cancel)?;
    let dy = calculate(sub_rational, &uy, k, &mut g3, &mut arithmetic, cancel)?;
    let b2 = calculate(mul_rational, b, b, &mut g10, &mut arithmetic, cancel)?;
    let a2 = calculate(mul_rational, a, a, &mut g11, &mut arithmetic, cancel)?;
    let u = calculate(add_rational, &b2, &a2, &mut g4, &mut arithmetic, cancel)?;
    let bdx = calculate(mul_rational, b, &dx, &mut g10, &mut arithmetic, cancel)?;
    let ady = calculate(mul_rational, a, &dy, &mut g11, &mut arithmetic, cancel)?;
    // V=(B,−A)，因此这里作差，避免新增带任意符号的规范值工厂。
    let dot = calculate(sub_rational, &bdx, &ady, &mut g12, &mut arithmetic, cancel)?;
    let v = calculate(mul_rational, &dot, &two, &mut g5, &mut arithmetic, cancel)?;
    let dx2 = calculate(mul_rational, &dx, &dx, &mut g10, &mut arithmetic, cancel)?;
    let dy2 = calculate(mul_rational, &dy, &dy, &mut g11, &mut arithmetic, cancel)?;
    let distance = calculate(add_rational, &dx2, &dy2, &mut g12, &mut arithmetic, cancel)?;
    let w = calculate(sub_rational, &distance, rho, &mut g6, &mut arithmetic, cancel)?;
    let v2 = calculate(mul_rational, &v, &v, &mut g10, &mut arithmetic, cancel)?;
    let uw = calculate(mul_rational, &u, &w, &mut g11, &mut arithmetic, cancel)?;
    let four_uw = calculate(mul_rational, &four, &uw, &mut g12, &mut arithmetic, cancel)?;
    let delta = calculate(sub_rational, &v2, &four_uw, &mut g7, &mut arithmetic, cancel)?;
    let delta_sign = delta.numerator().sign();
    if matches!(delta_sign, IntegerSign::Negative) {
        return Ok(CandidatePoints {
            points: CandidateKind::Empty,
        });
    }
    let twice_u = calculate(mul_rational, &two, &u, &mut g8, &mut arithmetic, cancel)?;
    let constant_x = matches!(b.numerator().sign(), IntegerSign::Zero);
    let constant_y = matches!(a.numerator().sign(), IntegerSign::Zero);
    let ax = if constant_x {
        calculate(add_rational, &ux, &zero, &mut g2, &mut arithmetic, cancel)?
    } else {
        let bv = calculate(mul_rational, b, &v, &mut g10, &mut arithmetic, cancel)?;
        let quotient = calculate(div_rational, &bv, &twice_u, &mut g11, &mut arithmetic, cancel)?;
        calculate(sub_rational, &ux, &quotient, &mut g2, &mut arithmetic, cancel)?
    };
    let ay = if constant_y {
        calculate(add_rational, &uy, &zero, &mut g3, &mut arithmetic, cancel)?
    } else {
        let av = calculate(mul_rational, a, &v, &mut g10, &mut arithmetic, cancel)?;
        let quotient = calculate(div_rational, &av, &twice_u, &mut g11, &mut arithmetic, cancel)?;
        calculate(add_rational, &uy, &quotient, &mut g3, &mut arithmetic, cancel)?
    };
    if matches!(delta_sign, IntegerSign::Zero) {
        // 相切的唯一根即投影中心；不再物化 4u²、根内数或两次零根。
        let first = point(
            &ax,
            &ay,
            &zero,
            &zero,
            Some(&zero),
            Some(&zero),
            IntegerSign::Zero,
            IntegerSign::Zero,
            false,
            [o0, o1, o2, o3],
            &zero,
            &mut arithmetic,
            cancel,
        )?;
        if cancel.is_cancelled() {
            return Err(Error::new(ErrorCode::Cancelled));
        }
        return Ok(CandidatePoints {
            points: CandidateKind::One(first),
        });
    }
    let u2 = calculate(mul_rational, &u, &u, &mut g10, &mut arithmetic, cancel)?;
    let four_u2 = calculate(mul_rational, &four, &u2, &mut g9, &mut arithmetic, cancel)?;
    let bx = if constant_x {
        calculate(add_rational, &zero, &zero, &mut g6, &mut arithmetic, cancel)?
    } else {
        let b2 = calculate(mul_rational, b, b, &mut g10, &mut arithmetic, cancel)?;
        let numerator = calculate(mul_rational, &b2, &delta, &mut g11, &mut arithmetic, cancel)?;
        calculate(div_rational, &numerator, &four_u2, &mut g6, &mut arithmetic, cancel)?
    };
    let by = if constant_y {
        calculate(add_rational, &zero, &zero, &mut g4, &mut arithmetic, cancel)?
    } else {
        let a2 = calculate(mul_rational, a, a, &mut g10, &mut arithmetic, cancel)?;
        let numerator = calculate(mul_rational, &a2, &delta, &mut g11, &mut arithmetic, cancel)?;
        calculate(div_rational, &numerator, &four_u2, &mut g4, &mut arithmetic, cancel)?
    };
    // U 的最后读取已完成；G0/G1 作为准确根输出，保留 b 在 G6/G4，避免同槽读写。
    let rx = if constant_x {
        None
    } else {
        root(&bx, &mut g0, &mut arithmetic, cancel)?
    };
    let ry = if constant_y {
        None
    } else {
        root(&by, &mut g1, &mut arithmetic, cancel)?
    };
    let rx = if constant_x { Some(&zero) } else { rx.as_ref() };
    let ry = if constant_y { Some(&zero) } else { ry.as_ref() };
    let direction_x = b.numerator().sign();
    let direction_y = match a.numerator().sign() {
        IntegerSign::Positive => IntegerSign::Negative,
        IntegerSign::Negative => IntegerSign::Positive,
        IntegerSign::Zero => IntegerSign::Zero,
    };
    let first = point(
        &ax,
        &ay,
        &bx,
        &by,
        rx,
        ry,
        direction_x,
        direction_y,
        false,
        [o0, o1, o2, o3],
        &zero,
        &mut arithmetic,
        cancel,
    )?;
    // 负和零判别式已返回；此处只能完整交付两个不同参数根。
    let second = point(
        &ax,
        &ay,
        &bx,
        &by,
        rx,
        ry,
        direction_x,
        direction_y,
        true,
        [o4, o5, o6, o7],
        &zero,
        &mut arithmetic,
        cancel,
    )?;
    if cancel.is_cancelled() {
        return Err(Error::new(ErrorCode::Cancelled));
    }
    Ok(CandidatePoints { points: CandidateKind::Two(first, second) })
}

pub(crate) fn preflight(
    input: &LineCircleInput<'_, '_, '_>,
    workspace: &[u32],
    output: &[u32],
    capacity: &LineCircleCapacity,
) -> Result<()> {
    let invalid = || Error::new(ErrorCode::InternalInvariantViolation);
    if matches!(input.a.numerator().sign(), IntegerSign::Zero)
        && matches!(input.b.numerator().sign(), IntegerSign::Zero)
        || !matches!(input.radius_squared.numerator().sign(), IntegerSign::Positive)
    {
        return Err(invalid());
    }
    for value in [input.a, input.b, input.c, input.h, input.k, input.radius_squared] {
        if component_bits(value) > capacity.input_max_bits() {
            return Err(invalid());
        }
    }
    if workspace.len() < capacity.workspace_layout().capacity() || output.len() < capacity.output_layout().capacity() {
        return Err(invalid());
    }
    Ok(())
}

fn component_bits(value: &RationalRef<'_, '_>) -> u64 {
    value
        .numerator()
        .magnitude()
        .bit_len()
        .max(value.denominator().bit_len())
}
