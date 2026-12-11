//! 有理端点的四分之一圈倍数识别与精确刻度。

use super::super::{ArcInput, invariant, verify_arc_ratio_point};
use super::{
    orbit::root,
    plan::{fields, take},
    trial::view_trial,
};
use crate::{
    ArcDirection, ExactCoordinate, ExactPoint, PointInput, QualifiedFragment,
    overlap_preflight::observe,
    point_formula::{dot, encode_radical, zero},
    point_interpolation::copy_point,
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{
    FieldArithmetic, FieldStorage, IntegerSign, QuadraticComparisonCapacity, RationalRef,
    RationalSlot, field_integer, same_rational,
};

/// 只对实际相对圆心的非零有理向量确认 h 个有向直角。异域端点或不满足精确等式返回 None。
pub(super) fn classify(
    input: &ArcInput<'_, '_, '_>,
    storage: &mut FieldStorage<'_, 4>,
    cancel: CancellationToken<'_>,
) -> Result<Option<u32>> {
    observe(cancel)?;
    let [s, t] = input.endpoints;
    if root(s).is_some() || root(t).is_some() {
        return Ok(None);
    }
    let [ux, uy, vx, vy] = &mut storage.slots;
    let mut ops = FieldArithmetic {
        workspace: &mut storage.arithmetic,
        cancel,
    };
    let circle = input.circle;
    let ux = ops.sub(s.x.center(), circle.h, ux.reborrow())?;
    let uy = ops.sub(s.y.center(), circle.k, uy.reborrow())?;
    let vx = ops.sub(t.x.center(), circle.h, vx.reborrow())?;
    let vy = ops.sub(t.y.center(), circle.k, vy.reborrow())?;
    if zero(&ux) && zero(&uy) {
        return Err(invariant());
    }
    let nx = ux.negated(cancel)?;
    let ny = uy.negated(cancel)?;
    let cw = matches!(input.direction, ArcDirection::Clockwise);
    let (first, last) = if cw {
        ([&uy, &nx], [&ny, &ux])
    } else {
        ([&ny, &ux], [&uy, &nx])
    };
    for (h, [x, y]) in [(1, first), (2, [&nx, &ny]), (3, last)] {
        if same_rational(&vx, x, cancel)? && same_rational(&vy, y, cancel)? {
            return Ok(Some(h));
        }
    }
    Ok(None)
}

/// 数学准入只需检查 1..=9 的可能分母。多字正规分母无须转换为索引。
pub(super) fn admitted(turns: u32, ratio: &RationalRef<'_, '_>) -> bool {
    let [b] = ratio.denominator().limbs() else {
        return false;
    };
    (2 * turns) % b == 0 || (3 * turns) % b == 0
}

/// 试点构造与 AJ 所需初始化字数。此处最多一个根基，只为可访问的系数掩码保留幅值。
pub(super) fn words(width: usize) -> Result<usize> {
    fields::<11>(width)?
        .checked_add(FieldStorage::<144>::words(aj_slots(width), width)?)
        .ok_or_else(super::super::short)
}

fn aj_slots(w: usize) -> [usize; 144] {
    let mut widths = [0; 144];
    widths[2..5].fill(w);
    for i in (5..=117).step_by(8) {
        widths[i..i + 2].fill(w);
    }
    widths[125..129].fill(w);
    widths[131..144].fill(w);
    widths
}

/// 由精确 45° 或 30° 刻度生成试点，并绑定原始有向弧通过 AJ 后才交付。
pub(super) fn construct<'o>(
    source: QualifiedFragment<'_, '_, '_>,
    input: &ArcInput<'_, '_, '_>,
    h: u32,
    t: &RationalRef<'_, '_>,
    mut fields_slice: &mut [u32],
    width: usize,
    comparison: (&mut [u32], &QuadraticComparisonCapacity),
    turns: [&mut [u32]; 2],
    output: [[RationalSlot<'o>; 2]; 2],
    cancel: CancellationToken<'_>,
) -> Result<ExactPoint<'o>> {
    let [a] = t.numerator().magnitude().limbs() else {
        return Err(invariant());
    };
    let [b] = t.denominator().limbs() else {
        return Err(invariant());
    };
    let (grid, tick) = if 2 * h % b == 0 {
        (2, ((2 * h) / b) * a)
    } else {
        (3, ((3 * h) / b) * a)
    };
    let (mut constant, mut radical) = rotation(grid, tick)?;
    if matches!(input.direction, ArcDirection::Clockwise) {
        constant[1] = -constant[1];
        radical[1] = -radical[1];
    }
    let mut store = FieldStorage::from_buffer(
        take(&mut fields_slice, fields::<11>(width)?)?,
        [width; 11],
        width,
    )?;
    let mut aj = FieldStorage::from_buffer(fields_slice, aj_slots(width), width)?;
    let [u, v, p, q, term, scaled, square, xc, xr, yc, yr] = &mut store.slots;
    let mut ops = FieldArithmetic {
        workspace: &mut store.arithmetic,
        cancel,
    };
    let [start, _] = input.endpoints;
    let circle = input.circle;
    let ux = ops.sub(start.x.center(), circle.h, u.reborrow())?;
    let uy = ops.sub(start.y.center(), circle.k, v.reborrow())?;
    let basis_word = [grid];
    let basis = field_integer(IntegerSign::Positive, &basis_word, cancel)?;
    let two = field_integer(IntegerSign::Positive, &[2], cancel)?;
    let transform = |[x, y]: [i8; 2]| [[x, -y], [y, x]];
    let constant = transform(constant);
    let radical = transform(radical);
    let mut axis = |i: usize, origin, center, root| {
        let k = half_dot(
            constant[i],
            [&ux, &uy],
            &two,
            term,
            scaled,
            [p, q],
            &mut ops,
        )?;
        let center = ops.add(origin, &k, center)?;
        let k = half_dot(radical[i], [&ux, &uy], &two, term, scaled, [p, q], &mut ops)?;
        let radical = encode_radical(&basis, &k, root, square.reborrow(), &mut ops)?;
        Ok(ExactCoordinate { center, radical })
    };
    let candidate = ExactPoint {
        x: axis(0, circle.h, xc.reborrow(), xr.reborrow())?,
        y: axis(1, circle.k, yc.reborrow(), yr.reborrow())?,
    };
    let [x, y] = view_trial(&candidate, &mut store.arithmetic, cancel)?;
    let point = PointInput { x: &x, y: &y };
    if !verify_arc_ratio_point(source, point, t, &mut aj, turns, comparison, cancel)? {
        return Err(invariant());
    }
    copy_point(point, output, cancel)
}

fn half_dot<'s>(
    coefficients: [i8; 2],
    vector: [&RationalRef<'_, '_>; 2],
    two: &RationalRef<'_, '_>,
    value: &mut RationalSlot<'_>,
    out: &'s mut RationalSlot<'_>,
    work: [&mut RationalSlot<'_>; 2],
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<RationalRef<'s, 's>> {
    let words = coefficients.map(|i| [u32::from(i.unsigned_abs())]);
    let [a, b] = core::array::from_fn(|i| {
        let sign = match coefficients[i].cmp(&0) {
            core::cmp::Ordering::Equal => IntegerSign::Zero,
            core::cmp::Ordering::Less => IntegerSign::Negative,
            core::cmp::Ordering::Greater => IntegerSign::Positive,
        };
        field_integer(
            sign,
            if coefficients[i] == 0 { &[] } else { &words[i] },
            ops.cancel,
        )
    });
    let term = dot(vector, [&a?, &b?], value.reborrow(), work, ops)?;
    ops.div(&term, two, out.reborrow())
}

// 每行按 cos、sin 返回两个整数分量；有理与根式分量共享分母 2。
fn rotation(grid: u32, tick: u32) -> Result<([i8; 2], [i8; 2])> {
    let zero = [0, 0];
    Ok(match (grid, tick) {
        (2, 1) => (zero, [1, 1]),
        (2, 2) | (3, 3) => ([0, 2], zero),
        (2, 3) => (zero, [-1, 1]),
        (2, 4) | (3, 6) => ([-2, 0], zero),
        (2, 5) => (zero, [-1, -1]),
        (3, 1) => ([0, 1], [1, 0]),
        (3, 2) => ([1, 0], [0, 1]),
        (3, 4) => ([-1, 0], [0, 1]),
        (3, 5) => ([0, 1], [-1, 0]),
        (3, 7) => ([0, -1], [-1, 0]),
        (3, 8) => ([-1, 0], [0, -1]),
        _ => return Err(invariant()),
    })
}
