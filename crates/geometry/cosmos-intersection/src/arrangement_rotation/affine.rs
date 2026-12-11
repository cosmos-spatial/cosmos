use crate::{
    PointInput, event_merge::compare::Comparison,
    rational_steps::{calculate, constant}, segment_workspace::comparison, storage::slots,
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{
    IntegerSign, QuadraticBranch, QuadraticRef, QuadraticWorkspace, RadicalRef, RationalRef,
    RationalSlot, RationalWorkspace, compare_radical, mul_rational, sub_rational,
};
use core::cmp::Ordering;

/// 两权重槽归圆/圆行列式，三个保留槽归仿射有理中心和两根内数。
pub(crate) const AFFINE_SLOTS: usize = 5;

/// @brief 判定 a(x−h)−b(y−k) 的精确符号，P 允许两坐标独立编码同一二次域。
/// @pre 点及有理原点各分量≤L、a/b 各≤2L+1，两个工作区独占且已预检。
/// 两坐标中心差各≤2L+1，两个乘积各≤4L+3，相减≤8L+7。
/// 缩放根内数 a²β 或 b²δ 各≤5L+4，允许规范根式在缩放后有理退化。
/// 将右根项移至比较右侧，复用具名二次比较的位长和取消合同。
/// @complexity 固定次有理运算及一次实根式比较，时间 O(L³)，附加 O(L) 位。
pub(super) fn difference(
    point: PointInput<'_, '_, '_>,
    [a, b]: [&RationalRef<'_, '_>; 2],
    [h, k]: [&RationalRef<'_, '_>; 2],
    scratch: &mut [u32],
    limbs: usize,
    cmp: &mut Comparison<'_, '_>,
) -> Result<Ordering> {
    let [mut center, mut root_x, mut root_y] = slots::<3>(scratch, limbs);
    let (mut zero_n, mut zero_d) = ([0], [0]);
    let (p, x, y, zero) = {
        let QuadraticWorkspace {
            comparisons: [mut u, mut v, mut left, mut right, ..],
            mut arithmetic,
        } = comparison(cmp.workspace, cmp.capacity);
        let x_center = calculate(sub_rational, point.x.center(), h, &mut u, &mut arithmetic, cmp.cancel)?;
        let y_center = calculate(sub_rational, point.y.center(), k, &mut v, &mut arithmetic, cmp.cancel)?;
        let left = calculate(mul_rational, a, &x_center, &mut left, &mut arithmetic, cmp.cancel)?;
        let right = calculate(mul_rational, b, &y_center, &mut right, &mut arithmetic, cmp.cancel)?;
        let p = calculate(sub_rational, &left, &right, &mut center, &mut arithmetic, cmp.cancel)?;
        let x = scaled_root(a, point.x, &mut root_x, &mut u, &mut arithmetic, cmp.cancel)?;
        let y = scaled_root(b, point.y, &mut root_y, &mut v, &mut arithmetic, cmp.cancel)?;
        let zero = constant(
            0,
            RationalSlot { numerator: &mut zero_n, denominator: &mut zero_d },
            &mut arithmetic,
            cmp.cancel,
        )?;
        (p, x, y, zero)
    };
    compare_radical(
        radical(&p, x.as_ref())?,
        radical(&zero, y.as_ref())?,
        comparison(cmp.workspace, cmp.capacity),
        cmp.capacity,
        cmp.cancel,
    )
}

fn scaled_root<'s>(
    coefficient: &RationalRef<'_, '_>,
    value: &QuadraticRef<'_, '_, '_>,
    output: &'s mut RationalSlot<'_>,
    square: &mut RationalSlot<'_>,
    work: &mut RationalWorkspace<'_>,
    cancel: CancellationToken<'_>,
) -> Result<Option<(QuadraticBranch, RationalRef<'s, 's>)>> {
    let Some(radicand) = value.radicand() else { return Ok(None) };
    let sign = coefficient.numerator().sign();
    if matches!(sign, IntegerSign::Zero) {
        return Ok(None);
    }
    let same_sign = matches!(
        (sign, value.sign()),
        (IntegerSign::Positive, IntegerSign::Positive) | (IntegerSign::Negative, IntegerSign::Negative)
    );
    let branch = if same_sign {
        QuadraticBranch::Positive
    } else {
        QuadraticBranch::Negative
    };
    let a2 = calculate(mul_rational, coefficient, coefficient, square, work, cancel)?;
    let radicand = calculate(mul_rational, &a2, radicand, output, work, cancel)?;
    Ok(Some((branch, radicand)))
}

fn radical<'a, 'n, 'd>(
    center: &'a RationalRef<'n, 'd>,
    root: Option<&'a (QuadraticBranch, RationalRef<'n, 'd>)>,
) -> Result<RadicalRef<'a, 'n, 'd>> {
    match root {
        Some((branch, radicand)) => RadicalRef::new(center, *branch, radicand),
        None => Ok((&QuadraticRef::rational(center)).into()),
    }
}
