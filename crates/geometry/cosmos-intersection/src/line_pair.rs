//! 两条合法有理直线的行列式分派及 Cramer 交点。
use crate::{
    CandidatePoints, ExactCoordinate, ExactPoint, RationalLineInput,
    candidate_kind::CandidateKind,
    pair_capacity::LinePairCapacity,
    rational_steps::{calculate, put},
    storage::{chunks, slots, work},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{
    IntegerSign, RationalRef, RationalSlot, RationalWorkspace, div_rational, mul_rational,
    sub_rational,
};

/// 两条已核实非退化直线的全部载体交，`None` 表示两线重合。三个子式均用精确
/// 有理运算，结果借输出，与独占工作区和载体无关。固定次运算，H 为载体分量位数，
/// O(H³) 时间、O(H) 位存储。错误原样传回。
pub(crate) fn intersect<'o>(
    first: RationalLineInput<'_, '_, '_>,
    second: RationalLineInput<'_, '_, '_>,
    workspace: &mut [u32],
    output: &'o mut [u32],
    capacity: &LinePairCapacity,
    cancel: CancellationToken<'_>,
) -> Result<Option<CandidatePoints<'o>>> {
    let (minors, arithmetic) = workspace.split_at_mut(10 * capacity.minor_words);
    let [mut d, mut x, mut y, mut lhs, mut rhs] = slots::<5>(minors, capacity.minor_words);
    let mut arithmetic = work(chunks::<8>(arithmetic, capacity.arithmetic_words));
    let mut temporary = [&mut lhs, &mut rhs];
    let d = minor(
        [first.a, second.b],
        [second.a, first.b],
        &mut d,
        &mut temporary,
        &mut arithmetic,
        cancel,
    )?;
    let x = minor(
        [first.b, second.c],
        [second.b, first.c],
        &mut x,
        &mut temporary,
        &mut arithmetic,
        cancel,
    )?;
    let y = minor(
        [first.c, second.a],
        [second.c, first.a],
        &mut y,
        &mut temporary,
        &mut arithmetic,
        cancel,
    )?;
    // 两线法向量都非零。D=0 时，另外两个子式同时为零恰好成立于同一射影系数组，
    // 包括负比例重标度以及任一法向分量为零的情况。
    if zero(&d) {
        return Ok(if zero(&x) && zero(&y) {
            None
        } else {
            Some(CandidatePoints {
                points: CandidateKind::Empty,
            })
        });
    }
    let [x_slot, y_slot] = slots::<2>(output, capacity.coordinate_words);
    let x = ExactCoordinate {
        center: put(div_rational, &x, &d, x_slot, &mut arithmetic, cancel)?,
        radical: None,
    };
    let y = ExactCoordinate {
        center: put(div_rational, &y, &d, y_slot, &mut arithmetic, cancel)?,
        radical: None,
    };
    Ok(Some(CandidatePoints {
        points: CandidateKind::One(ExactPoint { x, y }),
    }))
}

fn minor<'s>(
    [a, b]: [&RationalRef<'_, '_>; 2],
    [c, d]: [&RationalRef<'_, '_>; 2],
    slot: &'s mut RationalSlot<'_>,
    [lhs, rhs]: &mut [&mut RationalSlot<'_>; 2],
    arithmetic: &mut RationalWorkspace<'_>,
    cancel: CancellationToken<'_>,
) -> Result<RationalRef<'s, 's>> {
    let lhs = calculate(mul_rational, a, b, lhs, arithmetic, cancel)?;
    let rhs = calculate(mul_rational, c, d, rhs, arithmetic, cancel)?;
    calculate(sub_rational, &lhs, &rhs, slot, arithmetic, cancel)
}

fn zero(value: &RationalRef<'_, '_>) -> bool {
    matches!(value.numerator().sign(), IntegerSign::Zero)
}
