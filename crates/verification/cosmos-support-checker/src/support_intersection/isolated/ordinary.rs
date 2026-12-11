use super::{check, payload::{PreparedContacts, PublishedSupportContacts, freeze}, select};
use crate::{
    PublishedSupport, PreparedSupport, check_complete_event_embedding, with_complete_contour_events,
    error::{observe, overflow}, publish::is_clean_entry, raw_publish::prepare_contour_support,
    support_intersection::{
        input::with_bound_open_fragments,
        query::{WORKING_SET_LIMIT, borrowed_bytes},
        regular::prepare_selected,
    },
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_runtime::ResourceLedger;
use core::ptr;

mod cost;
pub(super) mod curves;
#[cfg(test)]
mod release_sample;
#[cfg(test)]
mod tests;

/// 同一次普通交签发的闭曲线支撑和精确孤立点，二者拥有各自的存储。
pub type PublishedOrdinarySupportIntersection = (PublishedSupport, PublishedSupportContacts);

/// @brief 从同一份精确事件排列取得两份闭支撑的普通交。
/// @pre 两份输入使用相同单位、坐标系和平面方向。在本调用中保持只读。
/// @post 共曲段包含端点。孤立点按精确字典序排列且不属于任何共曲段。曲段可继续
/// 参与一维运算。两个载荷均自持，全部暂存归还后观察取消并一次移交。
/// @complexity 公共事件及独立嵌入沿用 [`super::isolated_contacts_published_supports`]。
/// V、E、J 分别为点数、原子边数、边来源数。互不接续的共同曲段在已检嵌入上直接冻结
/// 和核对，共有 O(V+E+J+W) 遍历及共圆弧的精确几何键排序，W 为实际载荷字数。其余共同
/// 曲段的投影、逐开间核对及局部规范化按实际共边和端点数另计。
/// @thread_safety 只借用不可变输入。独占同一份 16 GiB 账目和暂存，失败释放两个载荷。
pub fn ordinary_intersection_published_supports(
    a: &PublishedSupport, b: &PublishedSupport, cancel: CancellationToken<'_>, outer_control: u64,
) -> Result<PublishedOrdinarySupportIntersection> {
    observe(cancel)?;
    let fixed = cost::control_bytes()?.checked_add(outer_control).ok_or_else(overflow)?;
    let ledger = ResourceLedger::new(borrowed_bytes(a, b)?, fixed, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
    run([a, b], &ledger, cancel, || {})
}

fn run(
    inputs: [&PublishedSupport; 2], ledger: &ResourceLedger, cancel: CancellationToken<'_>,
    before_commit: impl FnOnce(),
) -> Result<PublishedOrdinarySupportIntersection> {
    if !is_clean_entry(ledger) {
        observe(cancel)?;
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let result = prepare(inputs, ledger, cancel).and_then(|(curves, points)| {
        before_commit();
        points.finish_with_curves(curves, cancel)
    });
    if result.is_err() {
        ledger.seal()?;
    }
    result
}

fn prepare<'l>(
    inputs: [&PublishedSupport; 2], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<(PreparedSupport<'l>, PreparedContacts<'l>)> {
    observe(cancel)?;
    let [a, b] = inputs;
    let split = a.edge_count();
    if split == 0 || b.edge_count() == 0 {
        let curves = prepare_selected(&[], [1, 1], ledger, cancel, |_| Ok(()))?;
        return Ok((curves, empty_points(ledger, cancel)?));
    }
    if ptr::eq(a, b) {
        let curves = with_bound_open_fragments([a], ledger, cancel, |source| {
            let contours = source.contours();
            prepare_contour_support(contours, contours.len(), source.bits(), ledger, cancel, |original| {
                source.verify([a], original, cancel)
            })
        })?;
        return Ok((curves, empty_points(ledger, cancel)?));
    }
    with_bound_open_fragments(inputs, ledger, cancel, |source| {
        let original = source.contours();
        with_complete_contour_events(original, original.len(), source.bits(), ledger, cancel, |complete| {
            source.verify(inputs, complete.events().original_contours(), cancel)?;
            let frozen = select::collect(complete, split, ledger, cancel)?;
            let checked = check_complete_event_embedding(complete, original, ledger, cancel)?;
            check::verify(&checked, split, frozen.payload(), ledger, cancel)?;
            let (left, right) = source.fragments().split_at(split);
            let curves = curves::prepare(&checked, [left, right], source.bits(), ledger, cancel)?;
            Ok((curves, frozen.prepare()?))
        })
    })
}

fn empty_points<'l>(ledger: &'l ResourceLedger, cancel: CancellationToken<'_>) -> Result<PreparedContacts<'l>> {
    freeze(0, 0, ledger, cancel, |_| Ok(()))?.prepare()
}
