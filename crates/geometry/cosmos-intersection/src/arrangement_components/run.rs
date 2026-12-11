use super::{partition, result::ArrangementComponents, storage::ArrangementComponentsStorage, subdivision};
use crate::{ArrangementRotation, event_merge::compare::Comparison, overlap_preflight::{invalid, observe}};
use cosmos_foundation::{CancellationToken, Result};

impl<'r, 'a, 'n, 'd> ArrangementRotation<'r, 'a, 'n, 'd> {
    /// @brief 补齐实际弧内水平极值，并建立连通分量、边界周期与自身外部周期。
    /// @pre 槽独占、已初始化并满足 `arrangement_components_capacity` 的布局。
    /// @post 原顶点环序、解析支撑及供应原子边的有向来源保持，全部半边左右侧均可查询。
    /// @complexity V/E 为原点/边数，C 为不同圆数，L 为分量位许可。保守时间
    /// O((V+E+C)L³)，控制槽 O(V+E+C)，幅值 O((C+1)L) 位，无分配。
    /// @warning 短槽在写入前检查。容量、算术与取消失败均不交付视图，暂存可复用。
    /// @thread_safety 成功结果借同批嵌入与已用存储，独占队列和数值区调用后即可复用。
    pub fn arrangement_components<'s, 'o>(
        &'s self,
        storage: ArrangementComponentsStorage<'s, 'o, '_>,
        cancel: CancellationToken<'_>,
    ) -> Result<ArrangementComponents<'s, 'a, 'n, 'd>>
    where
        'r: 's,
        'o: 's,
    {
        observe(cancel)?;
        let capacity = self.arrangement_components_capacity()?;
        let anchors = prefix(storage.anchors, capacity.anchor_slots())?;
        let amplitudes = prefix(storage.anchor_amplitudes, capacity.anchor_amplitudes_layout().capacity())?;
        let edges = prefix(storage.edges, capacity.edge_slots())?;
        let offsets = prefix(storage.atom_offsets, capacity.atom_offset_slots())?;
        let left_next = prefix(storage.left_next, capacity.half_edge_slots())?;
        let right_next = prefix(storage.right_next, capacity.half_edge_slots())?;
        let left_cycles = prefix(storage.left_cycles, capacity.half_edge_slots())?;
        let cycle_starts = prefix(storage.cycle_starts, capacity.half_edge_slots())?;
        let vertex_components = prefix(storage.vertex_components, capacity.vertex_slots())?;
        let components = prefix(storage.components, capacity.vertex_slots())?;
        let queue = prefix(storage.queue, capacity.vertex_slots())?;
        let workspace = prefix(storage.workspace, capacity.workspace_layout().capacity())?;
        let mut cmp = Comparison { workspace, capacity: &capacity.comparison, cancel };

        let subdivision = subdivision::build(self, anchors, edges, offsets, amplitudes, capacity.anchor_words, &mut cmp)?;
        let half_count = 2 * subdivision.edges.len();
        let left_next = &mut left_next[..half_count];
        let right_next = &mut right_next[..half_count];
        let left_cycles = &mut left_cycles[..half_count];
        let vertex_components = &mut vertex_components[..subdivision.vertex_count()];
        partition::successors(&subdivision, left_next, right_next, cancel)?;
        let cycle_count = partition::cycles(left_next, left_cycles, cycle_starts, cancel)?;
        let component_count = partition::components(&subdivision, left_cycles, vertex_components, components, queue, &mut cmp)?;
        observe(cancel)?;
        Ok(ArrangementComponents {
            subdivision, left_next, right_next, left_cycles, vertex_components,
            cycle_starts: &cycle_starts[..cycle_count], components: &components[..component_count],
        })
    }
}

fn prefix<T>(slots: &mut [T], count: usize) -> Result<&mut [T]> {
    slots.get_mut(..count).ok_or_else(invalid)
}
