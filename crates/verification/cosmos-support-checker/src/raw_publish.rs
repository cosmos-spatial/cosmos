use crate::{
    PublishedSupport, RawContourBatch, complete_events::{slots, with_complete_contour_events},
    error::{observe, overflow},
    publish::{PreparedSupport, is_clean_entry, prepare_from_original},
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_intersection::{CanonicalSupportStorage, CompleteEventMerge, ContourInput};
use cosmos_runtime::ResourceLedger;

mod control;
pub(crate) use control::geometry_bytes;

const WORKING_SET_LIMIT: u64 = 16 * 1024 * 1024 * 1024;

/// 计入同批事件、一维规范化、冻结检查、移交及取消的固定控制成本。
/// 调用方另计原始借用、轮廓适配和来源绑定的控制。批量申请各自向同一账目登记。
pub fn contour_support_control_bytes() -> Result<u64> {
    let bridge = core::mem::size_of::<(
        &[ContourInput<'_, '_, '_>], &ResourceLedger, CancellationToken<'_>,
        usize, [u64; 2], Result<PreparedSupport<'_>>, Result<()>,
        &CompleteEventMerge<'_, '_, '_, '_, '_>,
    )>();
    control::geometry_bytes()?.checked_add(u64::try_from(bridge).map_err(|_| overflow())?)
        .ok_or_else(overflow)
}

/// @brief 供库内派生入口从同次计量的精确轮廓冻结一维规范支撑。
/// @pre `source_count` 为片段总数。`component_bits` 分别覆盖载体和端点的有理分量位长。
/// Open 账目覆盖当前借用、适配、来源检查及 [`contour_support_control_bytes`]。
/// @post `verify_original` 核对实际用于生成候选的轮廓。随后本组件独立核对同批支撑的
/// 冻结几何、拓扑和有向来源。暂存归还后，返回值仍独占同一冻结载荷并绑定本账目。
/// @complexity 除调用方的来源核对，沿用 [`publish_raw_support`] 的几何阶段。
/// @thread_safety 调用独占暂存。调用方释放其余暂存再调用 [`PreparedSupport::finish`]，
/// 失败时封账。本步保持账目 Open，无提前签发。
pub fn prepare_contour_support<'l>(
    contours: &[ContourInput<'_, '_, '_>],
    source_count: usize,
    component_bits: [u64; 2],
    ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
    verify_original: impl FnOnce(&[ContourInput<'_, '_, '_>]) -> Result<()>,
) -> Result<PreparedSupport<'l>> {
    with_complete_contour_events(contours, source_count, component_bits, ledger, cancel, |events| {
        verify_original(events.events().original_contours())?;
        prepare_from_events(events, contours, component_bits, ledger, cancel)
    })
}

/// @brief 从同批原始精确线弧构建并独立核对 DR-6 一维规范支撑。
/// @param contours 依遍历次序提交片段，支持开放、闭合轮廓和空批次。
/// @param cancel 同步调用的取消信号，空 token 表示恒不取消。
/// @pre 同批坐标单位、坐标系及平面方向一致。调用期间输入有效且只读。
/// @return 成功返回自持精确结果；轮廓声明、几何资格、预算、实际分配、容量、
/// 独立检查及取消错误保持各自类别。
/// @post 自交和自接触的异载体交点在各载体上分段，重走同一曲段共享几何且保留
/// 各次有向来源。解析弧及精确点可在原输入和暂存全部归还后继续读取与求交。
/// @complexity N 为原始出现数，K 为实际闭盒候选对数。借用准备与闭盒扫描共用
/// O(N log(N+1)) 次比较和 O(K log(N+1)) 次索引操作。归并、规范化和冻结核对沿用
/// [`crate::with_complete_contour_events`]、[`CompleteEventMerge::canonical_support`] 和
/// [`crate::publish_canonical_support`] 的复杂度，三步的存储按实际共存范围计量。
/// @note 精确计算沿用输入坐标，不作网格转换。准备按逐出现借用保守上界准入，
/// 几何阶段按实际输入地址并集计费，各受 16 GiB 上限约束。
/// @thread_safety 暂存和账目独占。在所有临时责任归还后观察取消并移交载荷。
pub fn publish_raw_support(
    contours: &[ContourInput<'_, '_, '_>],
    cancel: CancellationToken<'_>,
) -> Result<PublishedSupport> {
    publish_raw_support_with_outer_control(contours, cancel, 0)
}

/// 沿用原始支撑发布，并在借用准备与几何阶段计入仍存活的上层字节。
/// 原始批已计的轮廓、片段、数值对象及幅值由调用方从 `outer_control` 扣除。
pub fn publish_raw_support_with_outer_control(
    contours: &[ContourInput<'_, '_, '_>],
    cancel: CancellationToken<'_>,
    outer_control: u64,
) -> Result<PublishedSupport> {
    observe(cancel)?;
    let preparation = control::preparation_bytes()?.checked_add(outer_control).ok_or_else(overflow)?;
    let batch = RawContourBatch::measure(contours, WORKING_SET_LIMIT, preparation, cancel)?;
    let geometry = control::geometry_bytes()?.checked_add(outer_control).ok_or_else(overflow)?;
    let ledger = ResourceLedger::new(batch.borrowed_bytes(), geometry, WORKING_SET_LIMIT, WORKING_SET_LIMIT)?;
    run(&batch, &ledger, cancel, || {})
}

fn run(
    batch: &RawContourBatch<'_, '_, '_, '_>,
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    before_commit: impl FnOnce(),
) -> Result<PublishedSupport> {
    if !is_clean_entry(ledger) {
        observe(cancel)?;
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let result = batch.with_complete_events(ledger, cancel, |events| {
        prepare_from_events(events, batch.contours(), batch.component_bits(), ledger, cancel)
    }).and_then(|prepared| {
        before_commit();
        prepared.finish(cancel)
    });
    if result.is_err() {
        ledger.seal()?;
    }
    result
}

/// 只有独立核对后的冻结载荷可以离开该作用域。锚点幅值比引用它的点槽先建立、后归还。
fn prepare_from_events<'l>(
    events: &CompleteEventMerge<'_, '_, '_, '_, '_>,
    original: &[ContourInput<'_, '_, '_>],
    bits: [u64; 2],
    ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<PreparedSupport<'l>> {
    let plan = events.canonical_support_capacity()?;
    let mut anchors = slots(ledger, plan.anchor_amplitudes_layout().capacity(), cancel)?;
    let mut points = slots(ledger, plan.point_slots(), cancel)?;
    let mut vertices = slots(ledger, plan.vertex_order_slots(), cancel)?;
    let mut edges = slots(ledger, plan.edge_slots(), cancel)?;
    let mut pieces = slots(ledger, plan.piece_slots(), cancel)?;
    let support = events.canonical_support(CanonicalSupportStorage {
        points: points.as_mut_slice(), vertex_order: vertices.as_mut_slice(),
        edges: edges.as_mut_slice(), pieces: pieces.as_mut_slice(),
        atom_order: slots(ledger, plan.atom_order_slots(), cancel)?.as_mut_slice(),
        workspace: slots(ledger, plan.workspace_layout().capacity(), cancel)?.as_mut_slice(),
        anchor_amplitudes: anchors.as_mut_slice(),
    }, cancel)?;
    prepare_from_original(&support, original, bits, ledger, cancel, |_| Ok(()))
}

#[cfg(test)]
mod tests;
