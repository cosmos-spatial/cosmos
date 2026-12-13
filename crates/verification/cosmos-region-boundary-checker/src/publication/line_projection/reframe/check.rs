//! 直接核同一直线与逐端二维坐标。验证过程不读取生产的偏移、比例或源序号。
use super::super::{
    PublishedLineProjection as Projection, result::Output, scalar::{Numbers, Value, identical},
};
use crate::error::{observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::RationalInputLimbs;
use cosmos_numeric::{
    FieldArithmetic, FieldStorage, IntegerSign, QuadraticBranch, RationalRef, same_rational,
};

/// 两个叉积为零且方向内积非零，内积为负时实际两轴方向相反。
fn reversed(
    [ox, oy, dx, dy]: &[RationalRef<'_, '_>; 4], [ax, ay, ex, ey]: &[RationalRef<'_, '_>; 4],
    storage: FieldStorage<'_, 8>, cancel: CancellationToken<'_>,
) -> Result<bool> {
    let FieldStorage { slots: [mut p, mut q, x, y, u, v, sum, _], mut arithmetic } = storage;
    let mut ops = FieldArithmetic { workspace: &mut arithmetic, cancel };
    let a = ops.mul(dx, ey, p.reborrow())?;
    let b = ops.mul(dy, ex, q.reborrow())?;
    require(same_rational(&a, &b, cancel)?)?;
    let x = ops.sub(ax, ox, x)?;
    let y = ops.sub(ay, oy, y)?;
    let a = ops.mul(&x, dy, u)?;
    let b = ops.mul(&y, dx, v)?;
    require(same_rational(&a, &b, cancel)?)?;
    let a = ops.mul(dx, ex, p)?;
    let b = ops.mul(dy, ey, q)?;
    let dot = ops.add(&a, &b, sum)?;
    match dot.numerator().sign() {
        IntegerSign::Zero => Err(rejected()),
        IntegerSign::Positive => Ok(false),
        IntegerSign::Negative => Ok(true),
    }
}

/// 每一轴的有理部分和带号根项必须分别相同。方向的零分量会消去该轴的根项。
fn endpoint(
    [old, new]: [Value<'_>; 2], source: &[RationalRef<'_, '_>; 4], target: &[RationalRef<'_, '_>; 4],
    width: usize, work: &mut [u32], numbers: &mut Numbers<'_, '_>,
) -> Result<()> {
    let cancel = numbers.cancel;
    let old = numbers.scalar(old)?;
    let new = numbers.scalar(new)?;
    // 原端点来自已发布投影。新端点仍须证明根内数为正且非平方。
    new.quadratic(numbers)?;
    for i in 0..2 {
        let FieldStorage { slots: [p, q, a, b, d2, e2, r, s], mut arithmetic } =
            FieldStorage::from_buffer(work, [width; 8], width)?;
        let mut ops = FieldArithmetic { workspace: &mut arithmetic, cancel };
        let (d, e) = (&source[i + 2], &target[i + 2]);
        let u = ops.mul(d, &old.center, p)?;
        let v = ops.mul(e, &new.center, q)?;
        let left = ops.add(&source[i], &u, a)?;
        let right = ops.add(&target[i], &v, b)?;
        require(same_rational(&left, &right, cancel)?)?;
        let sign = |k: &RationalRef<'_, '_>, branch: QuadraticBranch| {
            matches!(branch, QuadraticBranch::Negative) ^ matches!(k.numerator().sign(), IntegerSign::Negative)
        };
        let lhs = old.radical.as_ref().filter(|_| !matches!(d.numerator().sign(), IntegerSign::Zero));
        let rhs = new.radical.as_ref().filter(|_| !matches!(e.numerator().sign(), IntegerSign::Zero));
        match (lhs, rhs) {
            (Some((m, x)), Some((n, y))) => {
                require(sign(d, *m) == sign(e, *n))?;
                let u = ops.mul(d, d, d2)?;
                let v = ops.mul(e, e, e2)?;
                let r = ops.mul(&u, x, r)?;
                let s = ops.mul(&v, y, s)?;
                require(same_rational(&r, &s, cancel)?)?;
            }
            (None, None) => {}
            _ => return Err(rejected()),
        }
    }
    Ok(())
}

fn components<'a>(raw: [RationalInputLimbs<'a>; 4], numbers: &mut Numbers<'_, '_>) -> Result<[RationalRef<'a, 'a>; 4]> {
    let [a, b, c, d] = raw;
    Ok([numbers.rational(a)?, numbers.rational(b)?, numbers.rational(c)?, numbers.rational(d)?])
}

/// @brief 核对实际冻结帧、同线与同点。非零方向使每一世界点唯一对应一个参数。
/// @pre 原投影已发布，传入参数已按有理帧验证，所有暂存只用于本次调用。
/// @post 错序、错支、非规范值、换点或错帧均不签发。仅顺序借用实际记录。
/// @complexity N 个区间共 O(N+1) 次精确算术，工作位宽依输入及参数的真实幅值。
pub(super) fn output(
    input: &Projection, requested: [RationalInputLimbs<'_>; 4], output: &Output<'_>,
    width: usize, work: &mut [u32], numbers: &mut Numbers<'_, '_>,
) -> Result<()> {
    let cancel = numbers.cancel;
    output.directory().verify()?;
    require(output.count == input.interval_count())?;
    let frame = output.frame()?;
    let [a, b] = frame.origin;
    let [x, y] = frame.direction;
    let actual = [a, b, x, y].map(Into::into);
    for (value, required) in actual.into_iter().zip(requested) {
        require(identical(value, required, cancel)?)?;
    }
    let frame = input.frame()?;
    let [a, b] = frame.origin;
    let [x, y] = frame.direction;
    let source = components([a, b, x, y].map(Into::into), numbers)?;
    let target = components(actual, numbers)?;
    let storage = FieldStorage::from_buffer(work, [width; 8], width)?;
    let back = reversed(&source, &target, storage, cancel)?;
    for i in 0..input.interval_count() {
        observe(cancel)?;
        let old = input.interval(i).ok_or_else(rejected)?;
        let j = if back { output.count - 1 - i } else { i };
        let new = output.interval(j)?;
        require(old.is_point == new.is_point)?;
        let paired = if back { [new.end, new.start] } else { [new.start, new.end] };
        for (p, q) in [old.start, old.end].into_iter().zip(paired) {
            endpoint([p.into(), q.into()], &source, &target, width, work, numbers)?;
        }
    }
    Ok(())
}
