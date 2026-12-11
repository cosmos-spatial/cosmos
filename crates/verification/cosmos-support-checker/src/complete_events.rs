use crate::{
    CheckedEventEmbedding, EventEmbeddingStorage, event_embedding_capacity,
    embedding::verify_planned_embedding,
    error::{observe, overflow, require},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{
    CompleteEventMerge, ContourInput, EventMergeStorage, FragmentCandidateWorkspace,
    fragment_candidate_capacity, prepare_fragment_candidates,
};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

mod control;
pub use control::{contour_event_geometry_control_bytes, contour_event_numeric_leaf_bytes};
pub(crate) use control::contour_event_storage_control_bytes;

pub(crate) fn slots<'l, T: Default>(
    ledger: &'l ResourceLedger,
    count: usize,
    cancel: CancellationToken<'_>,
) -> Result<BudgetedScratch<'l, T>> {
    observe(cancel)?;
    let mut slots = BudgetedScratch::try_allocate(ledger, count)?;
    for _ in 0..count {
        observe(cancel)?;
        slots.push(T::default())?;
    }
    Ok(slots)
}

/// @brief 为同批原始轮廓建立完整闭盒候选和精确事件，交给同步消费函数。
/// @pre `source_count` 是原始片段出现总数。`carrier_bits` 和 `endpoint_bits` 分别覆盖
/// 载体和端点的有理分量实际位长。同次 Open 账目已计入输入及固定控制。
/// @post 消费函数看到与原轮廓绑定的完整事件，本函数的全部暂存于返回前归还。
/// 此处的凭据表明使用了完整候选。独立检查须继续消费同批原始轮廓与实际事件。
/// @complexity N 为原始出现数，K 为实际闭盒候选对数。布局和来源索引占 O(N+K) 槽，
/// 数值存储按实际位长许可规划。两遍扫描各用 O(N log(N+1)) 次闭盒精确比较和
/// O(K log(N+1)) 次索引操作，归并另对 O(N+K) 个观察量排序及展开实际来源。
/// @thread_safety 暂存独占，借用不能由消费函数带出。不建立跨调用缓存。
pub fn with_complete_contour_events<T>(
    contours: &[ContourInput<'_, '_, '_>],
    source_count: usize,
    [carrier_bits, endpoint_bits]: [u64; 2],
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
    consume: impl FnOnce(&CompleteEventMerge<'_, '_, '_, '_, '_>) -> Result<T>,
) -> Result<T> {
    observe(cancel)?;
    let plan = fragment_candidate_capacity(source_count, carrier_bits, endpoint_bits)?;
    let mut bounds = slots(ledger, plan.bounds_slots(), cancel)?;
    let mut events = slots(ledger, plan.event_slots(), cancel)?;
    let mut tree = slots(ledger, plan.tree_slots(), cancel)?;
    let mut workspace = BudgetedScratch::try_allocate_filled(ledger, plan.workspace_layout().capacity(), 0, cancel)?;
    let work = FragmentCandidateWorkspace {
        bounds: bounds.as_mut_slice(), events: events.as_mut_slice(),
        tree: tree.as_mut_slice(), workspace: workspace.as_mut_slice(),
    };
    let mut ranked = prepare_fragment_candidates(contours, work, &plan, cancel)?;
    let pair_count = ranked.count(cancel)?;
    let mut pairs = slots(ledger, pair_count, cancel)?;
    let candidates = ranked.generate(pairs.as_mut_slice(), cancel)?;
    require(candidates.pairs().len() == pair_count)?;
    drop((bounds, events, tree, workspace));

    let plan = candidates.plan_complete_event_merge(cancel)?;
    // 每对至多产生四次逐源切分。异载体至多两交点，同载体仅能按对方端点切分。
    // 每源先有一个开区间和两个端点；每次新增切点至多各添一条边来源和点来源。
    let cuts = pair_count.checked_mul(4).ok_or_else(overflow)?;
    let edge_coverage = source_count.checked_add(cuts).ok_or_else(overflow)?;
    let point_coverage = edge_coverage.checked_add(source_count).ok_or_else(overflow)?;
    let mut amplitudes = BudgetedScratch::try_allocate_filled(ledger, plan.pair_amplitudes_layout().capacity(), 0, cancel)?;
    let mut sources = slots(ledger, plan.source_slots(), cancel)?;
    let mut points = slots(ledger, plan.point_slots(), cancel)?;
    let mut order = slots(ledger, plan.order_slots(), cancel)?;
    let mut edges = slots(ledger, plan.edge_slots(), cancel)?;
    let mut point_sources = slots(ledger, point_coverage, cancel)?;
    let mut edge_sources = slots(ledger, edge_coverage, cancel)?;
    let cut_slots = plan.cut_slots();
    let workspace_words = plan.workspace_layout().capacity();
    let complete = plan.merge(EventMergeStorage {
        sources: sources.as_mut_slice(), points: points.as_mut_slice(),
        order: order.as_mut_slice(), cuts: slots(ledger, cut_slots, cancel)?.as_mut_slice(),
        edges: edges.as_mut_slice(), point_sources: point_sources.as_mut_slice(),
        edge_sources: edge_sources.as_mut_slice(),
        workspace: BudgetedScratch::try_allocate_filled(ledger, workspace_words, 0, cancel)?.as_mut_slice(),
        pair_amplitudes: amplitudes.as_mut_slice(),
    }, cancel)?;
    drop(pairs);
    consume(&complete)
}

/// @brief 按实测布局借用同次账目暂存，独立核对完整事件及其权威原始输入。
/// @pre 账目已覆盖仍存活的候选、输入及控制。待检查事件与原始轮廓属于同一次调用。
/// @post 暂存归还后，凭据仅借用已核事件。失败不签发凭据，原错误类别保持。
/// @complexity 与 `verify_event_embedding` 相同，另按需要的暂存容量顺序初始化。
pub fn check_complete_event_embedding<'s, 'b, 'o, 'a, 'n, 'd>(
    complete: &'s CompleteEventMerge<'b, 'o, 'a, 'n, 'd>,
    original: &[ContourInput<'_, '_, '_>],
    ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<CheckedEventEmbedding<'s, 'b, 'o, 'a, 'n, 'd>> {
    observe(cancel)?;
    let events = complete.events();
    require(core::ptr::eq(original, events.original_contours()))?;
    let plan = event_embedding_capacity(events, cancel)?;
    verify_planned_embedding(events, EventEmbeddingStorage {
        indices: slots(ledger, plan.indices_layout().capacity(), cancel)?.as_mut_slice(),
        workspace: BudgetedScratch::try_allocate_filled(ledger, plan.workspace_layout().capacity(), 0, cancel)?.as_mut_slice(),
    }, &plan, cancel)
}
