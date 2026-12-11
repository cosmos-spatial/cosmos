//! 共同二次域的点恒等式、二维有理内积与规范根项编码。

use crate::{PointInput, overlap_preflight::observe};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{
    FieldArithmetic, IntegerSign, QuadraticBranch, RationalRef, RationalSlot, same_rational,
};

pub(crate) fn zero(value: &RationalRef<'_, '_>) -> bool {
    matches!(value.numerator().sign(), IntegerSign::Zero)
}

/// 二次坐标的有理部分与根项唯一。两个带符号的无理根之差若是非零有理数，
/// 将一根移项再平方，就会推出另一根有理。
/// 因此只比较规范分量，O(K) 字时间、O(1) 控制空间，无写入。
pub(crate) fn same_point(
    a: PointInput<'_, '_, '_>,
    b: PointInput<'_, '_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<bool> {
    observe(cancel)?;
    for (l, r) in [(a.x, b.x), (a.y, b.y)] {
        if l.sign() as u8 != r.sign() as u8 || !same_rational(l.center(), r.center(), cancel)? {
            return Ok(false);
        }
        if let (Some(p), Some(q)) = (l.radicand(), r.radicand())
            && !same_rational(p, q, cancel)?
        {
            return Ok(false);
        }
    }
    Ok(true)
}

pub(crate) fn dot<'o>(
    [x, y]: [&RationalRef<'_, '_>; 2],
    [a, b]: [&RationalRef<'_, '_>; 2],
    output: RationalSlot<'o>,
    [p, q]: [&mut RationalSlot<'_>; 2],
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<RationalRef<'o, 'o>> {
    let first = ops.mul(x, a, p.reborrow())?;
    let second = ops.mul(y, b, q.reborrow())?;
    ops.add(&first, &second, output)
}

/// 共同域的非零系数编码成有符号正根。乘以非零有理平方保持正非平方资格。
pub(crate) fn encode_radical<'o>(
    d: &RationalRef<'_, '_>,
    coefficient: &RationalRef<'_, '_>,
    output: RationalSlot<'o>,
    square: RationalSlot<'_>,
    ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<Option<(QuadraticBranch, RationalRef<'o, 'o>)>> {
    let branch = match coefficient.numerator().sign() {
        IntegerSign::Zero => return Ok(None),
        IntegerSign::Positive => QuadraticBranch::Positive,
        IntegerSign::Negative => QuadraticBranch::Negative,
    };
    let square = ops.mul(coefficient, coefficient, square)?;
    Ok(Some((branch, ops.mul(&square, d, output)?)))
}
