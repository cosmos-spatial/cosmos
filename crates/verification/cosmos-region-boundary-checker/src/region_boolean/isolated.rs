use super::{Execution, LineArc, PublishedRegion, control::dimension_control_bytes, invariant, is_clean_entry, pair_ledger};
use crate::{
    error::{capacity_error, observe},
    publication::{PreparedIsolatedContacts, PublishedIsolatedContacts, isolated_publication_control_bytes, prepare_isolated_contacts},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::ResourceLedger;
use core::mem::size_of;

/// @brief 提取两份有界闭线弧区域普通交的全部孤立点。
/// @pre 两份已发布区域采用相同的坐标合同，支持孔、多分量、空区域及借用同一对象。
/// @post 按精确 (x,y) 字典序去重，坐标保留有理或实二次值。面积和非零曲段可在其他位置共存。
/// @return 返回自持只读结果。没有孤立点时返回空结果。取消、预算、容量与检查失败分别返回。
/// @complexity 共同排列及材料核验沿用线弧布尔输入阶段。C、V、E 分别为轮廓、顶点、
/// 子边数，L 为冻结载荷字数。提取及检查共用 O(C+V+E+L) 时间，
/// 额外动态存储为 O(V) 个检查标记及 O(L) 个结果字。
/// @thread_safety 只借用不可变输入，使用调用私有账目。最后一次取消观察在全部暂存释放后。
pub fn isolated_contacts_published_regions(
    a: &PublishedRegion,
    b: &PublishedRegion,
    cancel: CancellationToken<'_>,
) -> Result<PublishedIsolatedContacts> {
    observe(cancel)?;
    let ledger = pair_ledger(a, b, isolated_control_bytes()?)?;
    run_isolated([a, b], &ledger, cancel, |_| {}, || {})
}

pub(super) fn isolated_control_bytes() -> Result<u64> {
    // 沿用线弧两输入及出边扫描的固定控制，另计适配链上的结果、终裁和封存。
    let output = 6 * size_of::<Result<PreparedIsolatedContacts<'_>>>()
        + 3 * size_of::<Result<PublishedIsolatedContacts>>()
        + size_of::<(&Execution<'_, '_>, fn(&mut [u32]), &ResourceLedger, [CancellationToken<'_>; 3])>();
    dimension_control_bytes()?.checked_add(isolated_publication_control_bytes()?)
        .and_then(|bytes| bytes.checked_add(output as u64)).ok_or_else(capacity_error)
}

pub(super) fn run_isolated(
    inputs: [&PublishedRegion; 2],
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    before_freeze: fn(&mut [u32]),
    before_commit: impl FnOnce(),
) -> Result<PublishedIsolatedContacts> {
    let entry = observe(cancel);
    if !is_clean_entry(ledger) {
        entry?;
        return Err(invariant());
    }
    let execute = Execution { ledger, cancel, domain: LineArc };
    let result = entry.and_then(|()| {
        execute.adapt(inputs, &|a, b| prepare_isolated_contacts([a, b], ledger, cancel, before_freeze))
    }).and_then(|prepared| {
        before_commit();
        prepared.finish(cancel)
    });
    if result.is_err() {
        ledger.seal()?;
    }
    result
}
