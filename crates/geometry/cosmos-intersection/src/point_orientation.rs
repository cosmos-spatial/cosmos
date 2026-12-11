//! 由点对循环和构造真实三点行列式。

use crate::{PointInput, overlap_preflight::observe, point_components::decompose};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::{
    FieldArithmetic, FieldStorage, IntegerSign, RationalRef, RationalSlot, field_integer,
    multiradical_sign,
};
use core::cmp::Ordering;

/// 返回 det(P₁−P₀,P₂−P₀) 的真符号。零覆盖重复点及实际共线。
/// 三个点各自共享一个二次域，点间根基可不同或相关；输入在同一坐标合同下。
/// 槽依次给换基 4、系数 8、点对乘加 5、符号核 13。只构建实际根数的系数前缀，
/// 无需为普通输入准备理论最坏位宽。无分配或共享写。错误不成为相等。
/// K 为最大输入有理分量位长，保守时间 O(K³)，额外位空间 O(K)，槽须初始化且独占。
pub fn orientation_three_points(
    [p, q, r]: [PointInput<'_, '_, '_>; 3],
    storage: &mut FieldStorage<'_, 30>,
    cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    observe(cancel)?;
    let (initial, sign_slots) = storage.slots.split_at_mut(17);
    let [
        pf,
        qf,
        rf,
        ratio,
        c0,
        c1,
        c2,
        c3,
        c4,
        c5,
        c6,
        c7,
        d0,
        d1,
        d2,
        m0,
        m1,
    ] = initial
    else {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    };
    let mut ops = FieldArithmetic {
        workspace: &mut storage.arithmetic,
        cancel,
    };
    let points = [
        decompose(p, pf.reborrow(), ratio.reborrow(), &mut ops)?,
        decompose(q, qf.reborrow(), ratio.reborrow(), &mut ops)?,
        decompose(r, rf.reborrow(), ratio.reborrow(), &mut ops)?,
    ];
    let zero = field_integer(IntegerSign::Zero, &[], cancel)?;
    let mut roots = [&zero; 3];
    let mut count = 0;
    let bits = points.each_ref().map(|p| match p.radicand {
        None => 0,
        Some(d) => {
            roots[count] = d;
            count += 1;
            1usize << (count - 1)
        }
    });
    let mut values = [None, None, None, None, None, None, None, None];
    for (mask, output) in [c0, c1, c2, c3, c4, c5, c6, c7]
        .into_iter()
        .take(1 << count)
        .enumerate()
    {
        let term = |i: usize| -> [&RationalRef<'_, '_>; 2] {
            if mask & bits[i] == 0 {
                points[i].center
            } else {
                let [x, y] = &points[i].coefficients;
                [x, y]
            }
        };
        let [pt, qt, rt] = [term(0), term(1), term(2)];
        let mut terms = [None, None, None];
        for (i, (x, y, out)) in [
            (pt, qt, d0.reborrow()),
            (qt, rt, d1.reborrow()),
            (rt, pt, d2.reborrow()),
        ]
        .into_iter()
        .enumerate()
        {
            if mask & !(bits[i] | bits[(i + 1) % 3]) == 0 {
                terms[i] = Some(determinant(x, y, out, m0, m1, &mut ops)?);
            }
        }
        // 临时乘积已失活。用同一槽先合并两个循环项，再与第三项汇合。
        let [a, b, c] = terms.each_ref().map(|term| term.as_ref().unwrap_or(&zero));
        let partial = ops.add(a, b, m0.reborrow())?;
        values[mask] = Some(ops.add(&partial, c, output.reborrow())?);
    }
    let refs = values.each_ref().map(|v| v.as_ref().unwrap_or(&zero));
    let sign_slots: &mut [RationalSlot<'_>; 13] = sign_slots
        .try_into()
        .map_err(|_| Error::new(ErrorCode::InternalInvariantViolation))?;
    let mut sign_storage = FieldStorage {
        slots: sign_slots.each_mut().map(RationalSlot::reborrow),
        arithmetic: ops.workspace.reborrow(),
    };
    multiradical_sign(
        &roots[..count],
        &refs[..(1 << count)],
        &mut sign_storage,
        cancel,
    )
}

fn determinant<'o>(
    [x, y]: [&RationalRef<'_, '_>; 2],
    [u, v]: [&RationalRef<'_, '_>; 2],
    out: RationalSlot<'o>,
    first: &mut RationalSlot<'_>,
    second: &mut RationalSlot<'_>,
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<RationalRef<'o, 'o>> {
    let xv = ops.mul(x, v, first.reborrow())?;
    let yu = ops.mul(y, u, second.reborrow())?;
    ops.sub(&xv, &yu, out)
}
