//! 将同一个参数根分支映射到两坐标；输出槽独立于全部构造中间量。
use crate::{ExactCoordinate, ExactPoint, rational_steps::put};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{
    IntegerSign, QuadraticBranch, RationalRef, RationalSlot, RationalWorkspace, add_rational, sub_rational,
};

/// 将一份 σ 同时应用于 x/y，结果仅借四个独立输出有理槽。
/// ax/ay 是投影中心，bx/by 为非负根内数；Some(rx/ry) 是已经准确求出的非负有理根，
/// None 仅对应正非平方根内数，零方向须提供 Some(0)。这些前件由唯一载体调用点建立。
/// 两坐标形成成功后才交付点，任一步错误原传；失败输出可脏而不发布半点。
/// 常数次规范有理运算，K 为分量位数，保守时间 O(K³)、工作 O(K) 位。
/// 输入只读，输出及八槽工作区相互独占；无分配或共享可写状态。
pub(crate) fn point<'o>(
    ax: &RationalRef<'_, '_>,
    ay: &RationalRef<'_, '_>,
    bx: &RationalRef<'_, '_>,
    by: &RationalRef<'_, '_>,
    rx: Option<&RationalRef<'_, '_>>,
    ry: Option<&RationalRef<'_, '_>>,
    direction_x: IntegerSign,
    direction_y: IntegerSign,
    positive_sigma: bool,
    output: [RationalSlot<'o>; 4],
    zero: &RationalRef<'_, '_>,
    work: &mut RationalWorkspace<'_>,
    cancel: CancellationToken<'_>,
) -> Result<ExactPoint<'o>> {
    let [xc, xb, yc, yb] = output;
    // σ 是点级变量；y 的方向符号已取 −sign(A)，不得独立选择根。
    let x = coordinate(ax, bx, rx, direction_x, positive_sigma, xc, xb, zero, work, cancel)?;
    let y = coordinate(ay, by, ry, direction_y, positive_sigma, yc, yb, zero, work, cancel)?;
    Ok(ExactPoint { x, y })
}

fn coordinate<'o>(
    center: &RationalRef<'_, '_>,
    radicand: &RationalRef<'_, '_>,
    root: Option<&RationalRef<'_, '_>>,
    direction: IntegerSign,
    positive_sigma: bool,
    center_output: RationalSlot<'o>,
    radical_output: RationalSlot<'o>,
    zero: &RationalRef<'_, '_>,
    work: &mut RationalWorkspace<'_>,
    cancel: CancellationToken<'_>,
) -> Result<ExactCoordinate<'o>> {
    let positive = positive_sigma == matches!(direction, IntegerSign::Positive);
    match root {
        Some(root) => {
            let value = if positive {
                put(add_rational, center, root, center_output, work, cancel)?
            } else {
                put(sub_rational, center, root, center_output, work, cancel)?
            };
            Ok(ExactCoordinate {
                center: value,
                radical: None,
            })
        }
        None => {
            // 非平方资格来自先前 sqrt_rational 的 None；读取视图仍重新分类。
            let center = put(add_rational, center, zero, center_output, work, cancel)?;
            let radicand = put(add_rational, radicand, zero, radical_output, work, cancel)?;
            let branch = if positive {
                QuadraticBranch::Positive
            } else {
                QuadraticBranch::Negative
            };
            Ok(ExactCoordinate {
                center,
                radical: Some((branch, radicand)),
            })
        }
    }
}
