use super::complete::CompleteEventMerge;
use crate::{
    ContourInput, EventCandidatePair, EventMerge, EventMergeCapacity, EventMergeStorage, QualifiedContours,
    event_merge::{merge_qualified_fragment_events, support_point_bits}, event_merge_capacity,
};
use cosmos_foundation::{CancellationToken, Result};

/// 同批原始轮廓及其闭包围盒重叠对。完整候选由生成入口一次交付。
/// 私有字段把原始出现索引绑定到产生结果时的原轮廓顺序。
pub struct FragmentCandidates<'b, 'p, 'a, 'n, 'd> {
    pub(super) original: QualifiedContours<'b, 'a, 'n, 'd>,
    pub(super) pairs: &'p [EventCandidatePair],
}

impl<'b, 'a, 'n, 'd> FragmentCandidates<'b, '_, 'a, 'n, 'd> {
    /// 本闭盒候选所绑定、已检查片段资格的原轮廓。
    pub fn original_contours(&self) -> &'b [ContourInput<'a, 'n, 'd>] {
        self.original.contours()
    }

    /// 形成闭盒候选时核过的载体与原端点分量位数许可。
    pub fn component_limits(&self) -> (u64, u64) {
        { let [h, e] = self.original.limits(); (h, e) }
    }

    /// 从原始候选独立复访交点时的单对复用区和比较位数上界。O(1)，无申请。
    pub fn pair_recheck_layouts(&self) -> Result<(usize, usize, u64)> {
        let (h, e) = self.component_limits();
        crate::fragment_pair_recheck_layouts(h, e)
    }

    /// 展平的不同原始出现索引，每对较小索引在前。批内对的排列次序无语义。
    pub fn pairs(&self) -> &[EventCandidatePair] {
        self.pairs
    }

    /// 按本批实际候选对数规划兼容的通用归并容量，O(1)，不申请存储。
    pub fn merge_capacity(&self) -> Result<EventMergeCapacity> {
        let (h, e) = self.component_limits();
        event_merge_capacity(self.original.count(), self.pairs.len(), h, e)
    }

    /// @brief 将这批已绑定的候选交给精确求交和事件归并。
    /// @pre 按 `merge_capacity` 及实际覆盖预算预备独占、初始化的归并槽。
    /// @post 与该批轮廓全部实际交点对应的归并结果，保留原始来源。
    /// 结果只借原轮廓及归并存储，候选存储可结束借用。复杂度、取消及错误沿用
    /// `merge_fragment_events`。没有共享可写状态，同一套归并存储一次只供一个调用。
    pub fn merge_events<'s, 'w, 'o>(
        &self,
        storage: EventMergeStorage<'s, 'w, 'o, 'a, 'n, 'd>,
        cancel: CancellationToken<'_>,
    ) -> Result<EventMerge<'s, 'o, 'a, 'n, 'd>>
    where
        'b: 's,
    {
        crate::overlap_preflight::observe(cancel)?;
        let capacity = self.merge_capacity()?;
        merge_qualified_fragment_events(self.original, self.pairs, storage, &capacity, cancel)
    }

    /// @brief 归并完整候选并交付可派生一维规范支撑的同批事件。
    /// @pre 存储与 `merge_events` 相同，闭盒候选必须由整批生成入口取得。
    /// @post 结果只借原轮廓和归并存储，候选与临时工作区可立即复用。
    /// 归并错误及取消原传；另线性统计不同圆载体，供规范锚点容量计算。
    pub fn merge_complete_events<'s, 'w, 'o>(
        &self,
        storage: EventMergeStorage<'s, 'w, 'o, 'a, 'n, 'd>,
        cancel: CancellationToken<'_>,
    ) -> Result<CompleteEventMerge<'s, 'o, 'a, 'n, 'd>>
    where
        'b: 's,
    {
        crate::overlap_preflight::observe(cancel)?;
        let capacity = self.merge_capacity()?;
        self.merge_with_plan(storage, &capacity, support_point_bits(self.original.limits())?, cancel)
    }

    pub(super) fn merge_with_plan<'s, 'w, 'o>(
        &self,
        storage: EventMergeStorage<'s, 'w, 'o, 'a, 'n, 'd>,
        capacity: &EventMergeCapacity,
        point_bits: u64,
        cancel: CancellationToken<'_>,
    ) -> Result<CompleteEventMerge<'s, 'o, 'a, 'n, 'd>>
    where
        'b: 's,
    {
        let events = merge_qualified_fragment_events(self.original, self.pairs, storage, capacity, cancel)?;
        let circles = events.circle_carrier_count(cancel)?;
        crate::overlap_preflight::observe(cancel)?;
        Ok(CompleteEventMerge {
            events,
            carrier_bits: self.original.limits()[0],
            point_bits,
            circles,
        })
    }
}
