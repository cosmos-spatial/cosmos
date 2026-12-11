use crate::{
    ExactCoordinate, PointInput, carrier_construction::circle_equations::shifted,
    linear_image_check, point_components::decompose, point_formula::{dot, encode_radical},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{FieldArithmetic, FieldStorage, IntegerSign, RationalRef, RationalSlot, field_integer};

/// @brief 对共同二次域的已检精确点计算到有理点的平方距。
/// @pre 两个输出槽及工作槽相互独占，位容量由调用者按输入精确分量许可规划。
/// @post 输出为规范有理数或一层带号根式。平方距的单位为输入长度单位的平方。
/// @complexity O(K³) 位时间、O(K) 位暂存，K 为原分量的最大位长。
pub fn squared_point_distance<'o>(
    point: PointInput<'_, '_, '_>, query: [&RationalRef<'_, '_>; 2],
    [rational, root]: [RationalSlot<'o>; 2], storage: &mut FieldStorage<'_, 12>,
    cancel: CancellationToken<'_>,
) -> Result<ExactCoordinate<'o>> {
    let [factor, ratio, x, y, a, b, sum, vsum, weighted, constant, coefficient, square] = &mut storage.slots;
    let mut ops = FieldArithmetic { workspace: &mut storage.arithmetic, cancel };
    let point = decompose(point, factor.reborrow(), ratio.reborrow(), &mut ops)?;
    let [center, coefficient] = shifted(
        &point, query, [constant.reborrow(), coefficient.reborrow()], [x, y, a, b, sum, vsum, weighted], &mut ops,
    )?;
    let center = center.copy_to(rational, cancel)?;
    let radical = point.radicand().map(|d| encode_radical(d, &coefficient, root, square.reborrow(), &mut ops))
        .transpose()?.flatten();
    Ok(ExactCoordinate { center, radical })
}

/// @brief 按轴独立展开平方，按两份带号根项的乘积恒等式求合根。
/// @pre 接受受检的同域点，输出槽与两份暂存独占且分离。
/// @post 保留坐标原分支的符号。轴间根项完全相消时返回有理结果。
/// @complexity O(K³) 位时间、O(K) 位暂存，K 为原分量的最大位长。
pub fn squared_point_distance_check<'o>(
    point: PointInput<'_, '_, '_>, [qx, qy]: [&RationalRef<'_, '_>; 2],
    [rational, root]: [RationalSlot<'o>; 2], storage: &mut FieldStorage<'_, 12>,
    linear: &mut FieldStorage<'_, 10>, cancel: CancellationToken<'_>,
) -> Result<ExactCoordinate<'o>> {
    let [x, y, ax, ay, mut_a, mut_b, raw, rad, roots, total, ..] = &mut storage.slots;
    let mut ops = FieldArithmetic { workspace: &mut storage.arithmetic, cancel };
    let x = ops.sub(point.x.center(), qx, x.reborrow())?;
    let y = ops.sub(point.y.center(), qy, y.reborrow())?;
    let two = field_integer(IntegerSign::Positive, &[2], cancel)?;
    let ax = ops.mul(&x, &two, ax.reborrow())?;
    let ay = ops.mul(&y, &two, ay.reborrow())?;

    // 使用原坐标的根幅值，中心另按位移平方重建。
    let mixed = linear_image_check(point, [&ax, &ay], [raw.reborrow(), rad.reborrow()], linear, cancel)?;
    let zero = field_integer(IntegerSign::Zero, &[], cancel)?;
    let radial = ops.add(point.x.radicand().unwrap_or(&zero), point.y.radicand().unwrap_or(&zero), roots.reborrow())?;
    let displacement = dot([&x, &y], [&x, &y], total.reborrow(), [mut_a, mut_b], &mut ops)?;
    let center = ops.add(&displacement, &radial, rational)?;
    let radical = mixed.radical.map(|(sign, value)| {
        let value = value.copy_to(root, cancel)?;
        Ok((sign, value))
    }).transpose()?;
    Ok(ExactCoordinate { center, radical })
}
