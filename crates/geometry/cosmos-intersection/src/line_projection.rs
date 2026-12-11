//! 已发布闭片投影使用的无所有权数值原语。

use crate::{
    ArcDirection, ExactCoordinate, PointInput, RationalCircleInput, fragment_interval::ArcInterval,
    point_components::decompose, point_formula::{dot, encode_radical},
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_numeric::{FieldArithmetic, FieldStorage, IntegerSign, QuadraticBranch, QuadraticComparisonCapacity,
    RationalRef, RationalSlot, field_integer};
use core::cmp::Ordering;

/// 计算共同二次域点的有理线性泛函。零根系数精确退出，无理根按带号正非平方规范编码。
/// 两份输出与六槽暂存须独占且分离。结果只借输出。以 K 为原始分量最大位长，
/// 保守 O(K³) 位时间、O(K) 位工作。调用方持有预算并顺序复用暂存。
pub fn linear_image<'o>(
    point: PointInput<'_, '_, '_>, vector: [&RationalRef<'_, '_>; 2],
    [center, root]: [RationalSlot<'o>; 2], storage: &mut FieldStorage<'_, 6>,
    cancel: CancellationToken<'_>,
) -> Result<ExactCoordinate<'o>> {
    let [factor, ratio, p, q, coefficient, square] = &mut storage.slots;
    let mut ops = FieldArithmetic { workspace: &mut storage.arithmetic, cancel };
    let point = decompose(point, factor.reborrow(), ratio.reborrow(), &mut ops)?;
    let center = dot(point.center(), vector, center, [p, q], &mut ops)?;
    let radical = match point.radicand() {
        None => None,
        Some(radicand) => {
            let [x, y] = point.coefficients();
            let coefficient = dot([x, y], vector, coefficient.reborrow(), [p, q], &mut ops)?;
            encode_radical(radicand, &coefficient, root, square.reborrow(), &mut ops)?
        }
    };
    Ok(ExactCoordinate { center, radical })
}

/// 独立计算同一线性像，以两坐标加权后的根项平方 u、v 建立精确恒等式。
/// 共域保证 √(uv) 有理。反号时比较 u、v 决定差的符号，相消收为有理值。
/// 不重做生产的共同根基分解。输出、取消和复杂度同 `linear_image`。
pub fn linear_image_check<'o>(
    point: PointInput<'_, '_, '_>, [a, b]: [&RationalRef<'_, '_>; 2],
    [center, root]: [RationalSlot<'o>; 2], storage: &mut FieldStorage<'_, 10>,
    cancel: CancellationToken<'_>,
) -> Result<ExactCoordinate<'o>> {
    let [p, q, u, v, product, cross, doubled, sum, difference, spare] = &mut storage.slots;
    let mut ops = FieldArithmetic { workspace: &mut storage.arithmetic, cancel };
    let center = dot([point.x.center(), point.y.center()], [a, b], center, [p, q], &mut ops)?;
    let left = scaled_root(point.x, a, u.reborrow(), spare.reborrow(), &mut ops)?;
    let right = scaled_root(point.y, b, v.reborrow(), spare.reborrow(), &mut ops)?;
    let radical = match (left, right) {
        (None, None) => None,
        (Some((sign, magnitude)), None) | (None, Some((sign, magnitude))) => {
            Some((sign, magnitude.copy_to(root, cancel)?))
        }
        (Some((ls, u)), Some((rs, v))) => {
            let same_sign = ls as u8 == rs as u8;
            let order = if same_sign {
                Ordering::Greater
            } else {
                let delta = ops.sub(&u, &v, difference.reborrow())?;
                match delta.numerator().sign() {
                    IntegerSign::Negative => Ordering::Less,
                    IntegerSign::Zero => return Ok(ExactCoordinate { center, radical: None }),
                    IntegerSign::Positive => Ordering::Greater,
                }
            };
            let uv = ops.mul(&u, &v, product.reborrow())?;
            let uv = ops.sqrt(&uv, cross.reborrow())?
                .ok_or_else(|| Error::new(ErrorCode::CandidateRejected))?;
            let two = field_integer(IntegerSign::Positive, &[2], cancel)?;
            let twice = ops.mul(&uv, &two, doubled.reborrow())?;
            let sum = ops.add(&u, &v, sum.reborrow())?;
            let squared = if same_sign { ops.add(&sum, &twice, root)? } else { ops.sub(&sum, &twice, root)? };
            Some((if order == Ordering::Greater { ls } else { rs }, squared))
        }
    };
    Ok(ExactCoordinate { center, radical })
}

fn scaled_root<'o>(
    coordinate: &cosmos_numeric::QuadraticRef<'_, '_, '_>, weight: &RationalRef<'_, '_>,
    out: RationalSlot<'o>, square: RationalSlot<'_>, ops: &mut FieldArithmetic<'_, '_, '_>,
) -> Result<Option<(QuadraticBranch, RationalRef<'o, 'o>)>> {
    let Some(radicand) = coordinate.radicand() else { return Ok(None); };
    let sign = match weight.numerator().sign() {
        IntegerSign::Zero => return Ok(None),
        IntegerSign::Positive => coordinate.sign(),
        IntegerSign::Negative => if matches!(coordinate.sign(), IntegerSign::Positive) {
            IntegerSign::Negative
        } else {
            IntegerSign::Positive
        },
    };
    let branch = if matches!(sign, IntegerSign::Positive) { QuadraticBranch::Positive } else { QuadraticBranch::Negative };
    let square = ops.mul(weight, weight, square)?;
    Ok(Some((branch, ops.mul(&square, radicand, out)?)))
}

/// 在原有向闭弧上定位一个已经由同载体解析式取得的驻点。
/// 与普通闭片角序保持一致。必须确保驻点与两端都在该圆上，且两端不同。
/// 按精确二次坐标比较，允许驻点恰是端点。工作区由容量许可确定并独占复用。
pub fn stationary_on_arc(
    endpoints: [PointInput<'_, '_, '_>; 2], circle: RationalCircleInput<'_, '_, '_>,
    direction: ArcDirection, stationary: PointInput<'_, '_, '_>, work: &mut [u32],
    capacity: &QuadraticComparisonCapacity, cancel: CancellationToken<'_>,
) -> Result<bool> {
    let arc = ArcInterval::new(endpoints, circle, direction, work, capacity, cancel)?;
    arc.contains(stationary, work, capacity, cancel)
}
