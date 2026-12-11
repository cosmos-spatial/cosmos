use crate::{
    check::ExactNumbers,
    error::{observe, overflow, require},
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ContourInput, EventMerge, SupportPredicates};
use crate::pair_scan::{PairStorage, visit_crossings};

mod capacity;
mod incidence;
mod intervals;
mod original;
#[cfg(test)]
mod tests;

pub use capacity::{EventEmbeddingCapacity, event_embedding_capacity};

/// 已独立检查的事件几何、全部边端关联和有向开边来源。借用绑定实际只读事件批。
/// 本交接不覆盖点来源的派生游标、二维计算细分、面或材料成员。
pub struct CheckedEventEmbedding<'s, 'b, 'o, 'a, 'n, 'd> {
    events: &'s EventMerge<'b, 'o, 'a, 'n, 'd>,
}

impl<'s, 'b, 'o, 'a, 'n, 'd> CheckedEventEmbedding<'s, 'b, 'o, 'a, 'n, 'd> {
    /// 借出本次检查绑定的事件批，编号只在该批内解释。
    pub fn events(&self) -> &'s EventMerge<'b, 'o, 'a, 'n, 'd> {
        self.events
    }
}

/// 由调用方预留并计量的已初始化独占工作区。可复用到下一批。
pub struct EventEmbeddingStorage<'w> {
    pub indices: &'w mut [u64],
    pub workspace: &'w mut [u32],
}

/// @brief 核对候选实际原子边和全部原出现，不借用候选配对清单。
/// @pre `original` 是本次调用的权威轮廓切片，且与候选原始切片同一。独占槽由 `event_embedding_capacity`
/// 规划，借用与控制对象计入外层受控工作集。
/// @post 每个原出现双向铺回且准确保留方向；全部异载体交会对应共享端点，原子开边互斥，
/// 剩余同载体辅助切分保持实际源支撑。成功只借事件，未签发面或 Region。
/// @complexity N 原出现、V 顶点、E 原子边、J 覆盖记录、K 闭盒交叠对、L 分量位许可。
/// 时间 O((N log(N+1)+V+E log(E+1)+J log(J+1)+K log(N+V+E+2))L³)，
/// 暂存 O(N+E+J) 索引和 O(L) 幅值位，无动态分配。
/// @note 点切、重叠和跨切口弧按精确闭盒、同载体区间及单对根判定，错误原传。
/// 入口先观察取消，再核绑定和容量。原始出现验真后核实际边端从属，再使用区间序和独立根回查。
/// @thread_safety 无共享可写状态，失败后所有暂存可直接重用。
pub fn verify_event_embedding<'s, 'b, 'o, 'a, 'n, 'd>(
    events: &'s EventMerge<'b, 'o, 'a, 'n, 'd>,
    original: &[ContourInput<'_, '_, '_>],
    work: EventEmbeddingStorage<'_>,
    cancel: CancellationToken<'_>,
) -> Result<CheckedEventEmbedding<'s, 'b, 'o, 'a, 'n, 'd>> {
    observe(cancel)?;
    require(core::ptr::eq(original, events.original_contours()))?;
    let plan = event_embedding_capacity(events, cancel)?;
    verify_planned_embedding(events, work, &plan, cancel)
}

/// 仅供已绑定实际输入且刚用同一事件批定容的内部同步入口使用。
pub(crate) fn verify_planned_embedding<'s, 'b, 'o, 'a, 'n, 'd>(
    events: &'s EventMerge<'b, 'o, 'a, 'n, 'd>,
    work: EventEmbeddingStorage<'_>,
    plan: &EventEmbeddingCapacity,
    cancel: CancellationToken<'_>,
) -> Result<CheckedEventEmbedding<'s, 'b, 'o, 'a, 'n, 'd>> {
    observe(cancel)?;
    let indices = work
        .indices
        .get_mut(..plan.indices_layout().capacity())
        .ok_or_else(overflow)?;
    let words = work
        .workspace
        .get_mut(..plan.workspace_layout().capacity())
        .ok_or_else(overflow)?;
    let (source_map, indices) = indices.split_at_mut(events.source_count());
    let (claims, indices) = indices.split_at_mut(events.edge_source_count());
    let (edges, indices) = indices.split_at_mut(events.edge_count());
    let (incidences, broad) = indices.split_at_mut(2 * events.edge_count());
    let (pair_work, words) = words.split_at_mut(plan.pair_work);
    let (pair_output, words) = words.split_at_mut(plan.pair_output);
    let predicates = SupportPredicates::new(words, &plan.compare, cancel)?;
    let mut numbers = ExactNumbers { predicates, cancel };

    let input = original::Original::new(events, source_map, plan.pair_widths.original_bits(), &mut numbers)?;
    let endpoints = incidence::Incidences::new(events, &input, incidences, &mut numbers)?;
    intervals::verify(events, &input, edges, claims, &mut numbers)?;
    visit_crossings(
        input.len(), |id| input.pair_source(id),
        PairStorage { indices: broad, work: pair_work, output: pair_output },
        |first, second| plan.pair_widths.capacity(first, second), &mut numbers,
        |point, [a, b], numbers| endpoints.require_pair(point, [a.into(), b.into()], &input, numbers),
    )?;
    observe(cancel)?;
    Ok(CheckedEventEmbedding { events })
}
