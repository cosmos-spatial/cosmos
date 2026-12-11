use crate::Region;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, ErrorStage, Result};
use cosmos_intersection::{ContourClosure, ContourInput, PointInput, PrimitiveFragment, RationalLineInput};
use cosmos_numeric::{IntegerSign, QuadraticRef, RationalRef, integer_from_parts, natural_from_canonical_limbs};
use cosmos_region_boundary_checker::publish_raw_directed_region_with_outer_control;
use core::mem::size_of;

const COORDINATE_LIMIT: u32 = 1_000_000_000;
const TOKEN: CancellationToken<'static> = CancellationToken::empty();

/// @brief 把固定四条有向线段借入既有原始区域发布，材料始终在左。
/// @pre 坐标单位为整纳米。输入值通过范围及严格增序检查后建立分母为 1 的数值视图。
/// @post 返回自持已检区域，可在本函数的所有借用销毁后直接参与布尔。
/// @complexity 仅四边、四点和至多 30 位坐标幅值，适配时间及空间均为 O(1)，无分配。
/// @thread_safety 定长输入视图由本次同步调用持有，无共享可写状态。
pub(crate) fn publish(lower: [i32; 2], upper: [i32; 2]) -> Result<Region> {
    publish_with_outer_control(lower, upper, 0, TOKEN)
}

/// 与 `publish` 共用几何路径，计入调用方仍活的存储。
pub(crate) fn publish_with_outer_control(
    lower: [i32; 2], upper: [i32; 2], outer: u64, cancel: CancellationToken<'_>,
) -> Result<Region> {
    let input_error = |code| Error { code, stage: Some(ErrorStage::InputValidation), input_index: None };
    let [x0, y0, x1, y1] = [lower[0], lower[1], upper[0], upper[1]];
    let magnitudes = [x0, y0, x1, y1].map(i32::unsigned_abs);
    if magnitudes.iter().any(|&n| n > COORDINATE_LIMIT) {
        return Err(input_error(ErrorCode::CoordinateOutOfRange));
    }
    if x0 >= x1 || y0 >= y1 {
        return Err(input_error(ErrorCode::ContractMismatch));
    }

    let x_low = whole(x0, &magnitudes[0])?;
    let y_low = whole(y0, &magnitudes[1])?;
    let x_high = whole(x1, &magnitudes[2])?;
    let y_high = whole(y1, &magnitudes[3])?;
    let zero = whole(0, &0)?;
    let one = whole(1, &1)?;

    let [x0, y0, x1, y1] = [&x_low, &y_low, &x_high, &y_high].map(QuadraticRef::rational);
    let points = [
        PointInput { x: &x0, y: &y0 }, PointInput { x: &x1, y: &y0 },
        PointInput { x: &x1, y: &y1 }, PointInput { x: &x0, y: &y1 },
    ];
    let [bottom, right, top, left] = [
        y_low.negated(TOKEN)?, x_high.negated(TOKEN)?,
        y_high.negated(TOKEN)?, x_low.negated(TOKEN)?,
    ];
    let lines = [
        RationalLineInput { a: &zero, b: &one, c: &bottom },
        RationalLineInput { a: &one, b: &zero, c: &right },
        RationalLineInput { a: &zero, b: &one, c: &top },
        RationalLineInput { a: &one, b: &zero, c: &left },
    ];
    let fragments: [_; 4] = core::array::from_fn(|i| PrimitiveFragment::Segment {
        line: lines[i], endpoints: [points[i], points[(i + 1) % 4]],
    });
    let contours = [ContourInput { fragments: &fragments, closure: ContourClosure::Closed }];

    // 轮廓、片段、实际可读的数值对象和幅值随批次计费。零幅值借空片；
    // 其未借用的单字、适配游标和外层交接单独计入同一上限。
    let unborrowed_words = magnitudes.iter().filter(|&&limb| limb == 0).count();
    let control = size_of::<(
        [[i32; 2]; 4], [PointInput<'_, '_, '_>; 4], [RationalLineInput<'_, '_, '_>; 4],
        [Result<Region>; 2], Result<u64>, u64, usize,
    )>() + unborrowed_words * size_of::<u32>();
    publish_raw_directed_region_with_outer_control(&contours, cancel, crate::bridge::with_control(outer, control)?)
        .map(Region)
}

fn whole(value: i32, magnitude: &u32) -> Result<RationalRef<'_, 'static>> {
    let (sign, limbs) = match value.cmp(&0) {
        core::cmp::Ordering::Less => (IntegerSign::Negative, core::slice::from_ref(magnitude)),
        core::cmp::Ordering::Equal => (IntegerSign::Zero, &[][..]),
        core::cmp::Ordering::Greater => (IntegerSign::Positive, core::slice::from_ref(magnitude)),
    };
    let numerator = integer_from_parts(sign, natural_from_canonical_limbs(limbs, TOKEN)?, TOKEN)?;
    let denominator = natural_from_canonical_limbs(&[1], TOKEN)?;
    RationalRef::from_unit_denominator(numerator, denominator, TOKEN)
}
