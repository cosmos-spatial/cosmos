use super::{DirectedContour, IntegerContours, integer_contour_control_bytes, measure_integer_contours, with_integer_contours};
use crate::{PublishedSupport, error::{observe, overflow, require}, raw_publish::{contour_support_control_bytes, prepare_contour_support}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::ResourceLedger;
use core::mem::size_of;

pub(crate) const WORKING_SET_LIMIT: u64 = 16 * 1024 * 1024 * 1024;

/// @brief 从显式开闭的整纳米线弧轮廓构造已检规范支撑。
/// @pre 同一批次共用单位、坐标系和平面方向。
/// @post 原出现及邻接写入自持载荷，轮廓允许重走、相切及自交。
/// @complexity 转接 O(N+C)，借用扫描最坏 O(C log(C+1))，N 为片段数、C 为轮廓数。
/// 精确排列、发布和独立覆盖核对沿用 [`crate::publish_raw_support`]。
/// @thread_safety 调用独占账目和暂存。取消在全数暂存归还后再观察一次。
pub fn publish_integer_support(
    contours: &[DirectedContour<'_>], cancel: CancellationToken<'_>, outer_control: u64,
) -> Result<PublishedSupport> {
    observe(cancel)?;
    let input = IntegerContours::Declared(contours);
    let local = size_of::<([
        Result<crate::PreparedSupport<'_>>; 2
    ], [Result<PublishedSupport>; 2], [IntegerContours<'_>; 2], [usize; 2], [u64; 3])>() as u64;
    let fixed = contour_support_control_bytes()?.checked_add(local)
        .and_then(|cost| cost.checked_add(outer_control)).ok_or_else(overflow)?;
    let (count, ledger) = integer_contour_ledger(input, fixed, cancel)?;
    let result = with_integer_contours(input, count, &ledger, cancel, |adapted, bits| {
        prepare_contour_support(adapted, count, bits, &ledger, cancel, |original| {
            require(core::ptr::eq(adapted, original))
        })
    }).and_then(|prepared| prepared.finish(cancel));
    if result.is_err() {
        ledger.seal()?;
    }
    result
}

pub(crate) fn integer_contour_ledger(
    input: IntegerContours<'_>, fixed: u64, cancel: CancellationToken<'_>,
) -> Result<(usize, ResourceLedger)> {
    let fixed = fixed.checked_add(integer_contour_control_bytes()).ok_or_else(overflow)?;
    let (count, borrowed) = measure_integer_contours(input, fixed, WORKING_SET_LIMIT, cancel)?;
    let ledger = ResourceLedger::new(borrowed, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
    Ok((count, ledger))
}
