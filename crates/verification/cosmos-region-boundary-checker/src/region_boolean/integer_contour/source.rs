use super::DirectedFragment;
use crate::{
    PublishedRegion,
    error::{capacity_error, observe},
    region_boolean::{Execution, LineArc, WORKING_SET_LIMIT, raw, winding},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::FillRule;
use cosmos_runtime::ResourceLedger;
use cosmos_support_checker::{
    IntegerContours, integer_contour_control_bytes, measure_integer_contours,
    with_complete_contour_events, with_integer_contours,
};
use core::mem::size_of;

/// @brief 把整纳米轮廓接入同一受控精确排列和发布。None 请求严格边界。
/// @pre 源片段在同步调用内只读，附加控制为上层仍活的未计量字节。
/// @post 整数到有理数的转接无舍入，所有转接暂存先于结果提交归还。
/// @complexity N 为片段出现数，C 为轮廓数。几何转接 O(N+C) 时间和空间。
/// 借用范围计量最坏 O(C log(C+1)) 时间，排列另外计量。
/// @thread_safety 调用独占各层暂存及账目，最后一次取消观察在所有暂存归还后。
pub fn publish_integer_contours(
    contours: &[&[DirectedFragment]],
    rule: Option<FillRule>,
    cancel: CancellationToken<'_>,
    outer_control: u64,
) -> Result<PublishedRegion> {
    observe(cancel)?;
    let fixed = control_bytes(rule, outer_control)?;
    let (count, borrowed) = measure_integer_contours(IntegerContours::Closed(contours), fixed, WORKING_SET_LIMIT, cancel)?;
    let ledger = ResourceLedger::new(borrowed, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
    run(contours, count, rule, &ledger, cancel, || {})
}

fn run(
    contours: &[&[DirectedFragment]],
    count: usize,
    rule: Option<FillRule>,
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    before_commit: impl FnOnce(),
) -> Result<PublishedRegion> {
    let execution = Execution { ledger, cancel, domain: LineArc };
    let result = with_integer_contours(IntegerContours::Closed(contours), count, ledger, cancel, |contours, widths| {
        with_complete_contour_events(contours, count, widths, ledger, cancel, |complete| {
            execution.arrange(complete, contours, |faces, embedding| match rule {
                Some(rule) => execution.prepare_fill(faces, embedding, rule),
                None => execution.prepare_strict(faces, embedding, contours.len()),
            })
        })
    }).and_then(|prepared| {
        before_commit();
        prepared.finish(cancel)
    });
    if result.is_err() {
        ledger.seal()?;
    }
    result
}

fn control_bytes(rule: Option<FillRule>, outer: u64) -> Result<u64> {
    let entry = size_of::<(
        [Execution<'_, '_>; 2], [Option<FillRule>; 3], [Result<crate::publication::PreparedRegion<'_>>; 2],
        Result<PublishedRegion>,
    )>() as u64;
    raw::geometry_control_bytes()?
        .checked_add(entry).ok_or_else(capacity_error)?
        .checked_add(integer_contour_control_bytes()).and_then(|n| n.checked_add(outer))
        .and_then(|n| n.checked_add(rule.map_or(0, |_| winding::fixed_control_bytes())))
        .ok_or_else(capacity_error)
}

#[cfg(test)]
mod tests;
