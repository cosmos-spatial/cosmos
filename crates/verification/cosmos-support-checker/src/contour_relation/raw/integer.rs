use super::{ContourRelationConclusion, ContourSelfRelationConclusion, RelationScope, control, finish, recognize_checked, self_relation};
use crate::{
    DirectedContour, IntegerContours, with_integer_contours,
    error::{observe, overflow}, integer_contour::integer_contour_ledger,
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::ContourInput;
use cosmos_runtime::ResourceLedger;
use core::mem::size_of;

/// @brief 在每条整纳米轮廓内部识别穿越、接触或重复覆盖。
/// @post 报告中的两个出现均属于同一条原轮廓。无报告时各轮廓均无自身关系。
/// @complexity 共用 O(N+C) 转接，后续检查沿用 [`super::recognize_raw_self_relation`]。
/// @thread_safety 适配及几何使用同一账目。先归还暂存与封账，再观察最终取消。
pub fn recognize_integer_self_relation(
    contours: &[DirectedContour<'_>], cancel: CancellationToken<'_>, outer_control: u64,
) -> Result<ContourSelfRelationConclusion> {
    run(contours, cancel, outer_control, control::self_relation_geometry_bytes,
        |contours, _, _, ledger| self_relation::find(contours, ledger, cancel))
}

/// @brief 在不同原轮廓之间识别一处非零重叠、穿越或接触。
/// @post 报告始终指向不同的原轮廓。无报告时不同轮廓两两无共同几何。
/// 全批资格独立核对，同轮廓的重复覆盖和自交仍参与各自原始经过的恢复。
/// @complexity N 为片段数、C 为轮廓数、J 为事件开边来源数。共用 O(N+C) 转接与
/// [`super::recognize_raw_contour_relation`] 的全批事件及核验，分类额外扫描 O(J)。
/// @thread_safety 适配及几何使用同一账目。先归还暂存与封账，再观察最终取消。
pub fn recognize_integer_cross_contour_relation(
    contours: &[DirectedContour<'_>], cancel: CancellationToken<'_>, outer_control: u64,
) -> Result<ContourRelationConclusion> {
    run(contours, cancel, outer_control, control::geometry_bytes, |adapted, count, bits, ledger| {
        recognize_checked(adapted, count, bits, RelationScope::AcrossContours, ledger, cancel)
    })
}

fn run<T>(
    contours: &[DirectedContour<'_>], cancel: CancellationToken<'_>, outer_control: u64,
    geometry_bytes: impl FnOnce() -> Result<u64>,
    recognize: impl FnOnce(&[ContourInput<'_, '_, '_>], usize, [u64; 2], &ResourceLedger) -> Result<T>,
) -> Result<T> {
    observe(cancel)?;
    let local = size_of::<(
        [Result<T>; 3], [IntegerContours<'_>; 4], [&[ContourInput<'_, '_, '_>]; 3],
        [&ResourceLedger; 4], [CancellationToken<'_>; 5], [usize; 12], [u64; 6],
    )>() as u64;
    let fixed = geometry_bytes()?.checked_add(local).and_then(|cost| cost.checked_add(outer_control))
        .ok_or_else(overflow)?;
    let input = IntegerContours::Declared(contours);
    let (count, ledger) = integer_contour_ledger(input, fixed, cancel)?;
    let result = with_integer_contours(input, count, &ledger, cancel, |adapted, bits| {
        recognize(adapted, count, bits, &ledger)
    });
    finish(result, &ledger, cancel, || {})
}
