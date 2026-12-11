use super::{
    input::with_bound_open_fragments,
    query::{WORKING_SET_LIMIT, borrowed_bytes},
};
use crate::{
    PublishedSupport,
    complete_events::{check_complete_event_embedding, with_complete_contour_events},
    error::observe,
    publish::is_clean_entry,
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_runtime::ResourceLedger;
use core::ptr;
use payload::PreparedContacts;

mod check;
pub(crate) use check::{verify_point as verify_copied_point, verify_rational as verify_copied_rational};
mod control;
mod payload;
mod ordinary;
mod region_clip;
mod select;

pub use payload::PublishedSupportContacts;
pub use ordinary::{PublishedOrdinarySupportIntersection, ordinary_intersection_published_supports};
pub use region_clip::{
    PreparedWireRegionIntersection, prepare_wire_region_curves, prepare_wire_region_intersection,
    wire_region_output_control_bytes,
};

/// @brief 取两份已发布一维支撑普通交中的全部孤立点。
/// @param a 第一份规范支撑。
/// @param b 第二份规范支撑，允许与第一份是同一对象。
/// @param cancel 调用期间观察的取消信号，空 token 表示恒不取消。
/// @pre 两份输入使用同一坐标系、单位和平面方向，规范边均为非零闭片段且在调用内只读。
/// @return 自持有理或实二次坐标，按精确 `(x,y)` 字典序去重。表示容量、预算、实际申请、
/// 候选拒绝与取消保留各自错误类别。
/// @post 闭线段或解析闭弧的共同非零曲段覆盖其全部端点，包括其他边对在此处的相切和穿越。
/// 空输入或别名返回空。结果视图只借用返回对象，源与暂存均可先释放。
/// @complexity N 为两侧规范边数，K 为实际闭盒候选数，V 和 E 为事件顶点和原子边数，
/// J 为实际点/边来源记录数，W 为结果幅值字数，L 为精确分量位长。精确重借耗时 O(NL³)，
/// 候选扫描、归并和独立嵌入检查沿用 `with_complete_contour_events` 与
/// `check_complete_event_embedding`。选择及冻结检查增量 O(V+E+J+W) 时间，
/// 暂存 O(V) 槽，结果 O(V+W) 字。
/// @note 同一精确坐标即为同一点。精度沿用源规范支撑，不做制造网格转换。
/// @thread_safety 输入并发只读。整次调用独占一份 16 GiB 账目，暂存归还后再观察取消并发布。
pub fn isolated_contacts_published_supports(
    a: &PublishedSupport,
    b: &PublishedSupport,
    cancel: CancellationToken<'_>,
) -> Result<PublishedSupportContacts> {
    observe(cancel)?;
    let ledger = ResourceLedger::new(
        borrowed_bytes(a, b)?, control::control_bytes()?, WORKING_SET_LIMIT, WORKING_SET_LIMIT,
    )?;
    run([a, b], &ledger, cancel, || {})
}

fn run(
    inputs: [&PublishedSupport; 2],
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    before_commit: impl FnOnce(),
) -> Result<PublishedSupportContacts> {
    if !is_clean_entry(ledger) {
        observe(cancel)?;
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let result = prepare(inputs, ledger, cancel).and_then(|prepared| {
        before_commit();
        prepared.finish(cancel)
    });
    if result.is_err() {
        ledger.seal()?;
    }
    result
}

/// 两个独立选择阶段之间归还唯一的候选标记数组，保留实际冻结载荷用于核验。
fn prepare<'l>(
    inputs: [&PublishedSupport; 2],
    ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<PreparedContacts<'l>> {
    observe(cancel)?;
    let [a, b] = inputs;
    if a.edge_count() == 0 || b.edge_count() == 0 || ptr::eq(a, b) {
        return payload::freeze(0, 0, ledger, cancel, |_| Ok(()))?.prepare();
    }
    let split = a.edge_count();
    with_bound_open_fragments(inputs, ledger, cancel, |source| {
        let original = source.contours();
        with_complete_contour_events(original, original.len(), source.bits(), ledger, cancel, |complete| {
            source.verify(inputs, complete.events().original_contours(), cancel)?;
            let frozen = select::collect(complete, split, ledger, cancel)?;
            let checked = check_complete_event_embedding(complete, original, ledger, cancel)?;
            check::verify(&checked, split, frozen.payload(), ledger, cancel)?;
            frozen.prepare()
        })
    })
}

#[cfg(test)]
mod tests;
