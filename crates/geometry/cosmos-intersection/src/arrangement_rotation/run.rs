use super::{
    affine::AFFINE_SLOTS,
    capacity::{ArrangementRotationCapacity, ArrangementRotationPlan},
    germ::{self, Germ},
    result::ArrangementRotation,
    storage::ArrangementRotationStorage,
};
use crate::{
    CompleteEventMerge, EventMerge, FragmentIntersectionPoint, PointInput,
    event_merge::{compare::Comparison, sort::try_sort},
    fragment_interval::view,
    overlap_preflight::{invalid, observe},
};
use cosmos_foundation::{CancellationToken, Result};
use core::cmp::Ordering;

impl<'b, 'o, 'a, 'n, 'd> CompleteEventMerge<'b, 'o, 'a, 'n, 'd> {
    /// @brief 使用保守幅值布局构造本批原子开边的二维局部半边嵌入。
    /// @pre 所有槽独占且已初始化，满足本批 `arrangement_rotation_capacity` 的布局。
    /// 成功视图、失败、存储借用和执行复杂度见 `ArrangementRotationPlan::run`。
    pub fn arrangement_rotation<'s>(
        &'s self,
        storage: ArrangementRotationStorage<'s, '_>,
        cancel: CancellationToken<'_>,
    ) -> Result<ArrangementRotation<'s, 'a, 'n, 'd>>
    where
        'b: 's,
        'o: 's,
    {
        observe(cancel)?;
        let capacity = self.arrangement_rotation_capacity()?;
        rotate(self, &capacity, storage, cancel)
    }
}

impl<'s, 'a, 'n, 'd> ArrangementRotationPlan<'s, 'a, 'n, 'd> {
    /// @brief 消费本批计划，构造同一精确批次的二维局部半边嵌入。
    /// @pre 所有槽独占且已初始化，至少满足计划的布局。
    /// @post 每条原子开边形成两个反向半边。每个精确顶点的出边按逆时针环序排列。
    /// 每条半边沿终点处反向半边的环序前驱继续，来源仍绑定本批原子边。
    /// @complexity V 顶点、H=2E 半边、最大度 Δ、分量位许可 L。时间
    /// O(V+H+H log(Δ+1) L³)，使用 O(V+H) 个索引槽和 O(L) 位数值工作幅值。
    /// @warning 先观察取消，短槽在首写前拒绝。算术失败、几何分支重复及取消均无成功视图，
    /// 失败后可复用槽。
    /// @thread_safety 无分配或共享写。活结果独占借用索引槽，数值区返回后可立即复用。
    pub fn run<'r>(
        self,
        storage: ArrangementRotationStorage<'r, '_>,
        cancel: CancellationToken<'_>,
    ) -> Result<ArrangementRotation<'r, 'a, 'n, 'd>>
    where
        's: 'r,
    {
        observe(cancel)?;
        let Self { complete, capacity } = self;
        rotate(complete, &capacity, storage, cancel)
    }
}

fn rotate<'s, 'a, 'n, 'd>(
    complete: &'s CompleteEventMerge<'s, 's, 'a, 'n, 'd>,
    capacity: &ArrangementRotationCapacity,
    storage: ArrangementRotationStorage<'s, '_>,
    cancel: CancellationToken<'_>,
) -> Result<ArrangementRotation<'s, 'a, 'n, 'd>> {
    let offsets = storage.vertex_offsets.get_mut(..capacity.vertex_offset_slots()).ok_or_else(invalid)?;
    let outgoing = storage.outgoing.get_mut(..capacity.half_edge_slots()).ok_or_else(invalid)?;
    let left_next = storage.left_next.get_mut(..capacity.half_edge_slots()).ok_or_else(invalid)?;
    let workspace = storage.workspace.get_mut(..capacity.workspace_layout().capacity()).ok_or_else(invalid)?;
    let affine_words = capacity.affine_limb_capacity * (AFFINE_SLOTS * 2);
    let (affine, workspace) = workspace.split_at_mut(affine_words);
    let mut cmp = Comparison { workspace, capacity: &capacity.comparison, cancel };
    let events = complete.events();
    register_outgoing(events, offsets, outgoing, cancel)?;
    for (vertex, bounds) in offsets.windows(2).enumerate() {
        observe(cancel)?;
        let ring = &mut outgoing[bounds[0]..bounds[1]];
        if ring.len() > 1 {
            sort_ring(events, vertex, ring, affine, capacity.affine_limb_capacity, &mut cmp)?;
        }
        if let Some(&last) = ring.last() {
            // 每个出边编号在全部行中恰一次，前驱各一次，反向也一一对应。
            let mut predecessor = last;
            for &outgoing in ring.iter() {
                observe(cancel)?;
                left_next[outgoing ^ 1] = predecessor;
                predecessor = outgoing;
            }
        }
    }
    observe(cancel)?;
    Ok(ArrangementRotation {
        complete, geometry_bits: capacity.geometry_bits, vertex_offsets: offsets, outgoing, left_next,
    })
}

impl ArrangementRotation<'_, '_, '_, '_> {
    /// 分量最左原顶点处，向外切向的 x 分量非负，西向严格位于扇区内部。
    /// 从正 x 开始的环序中，西向前驱是最后一条上半平面分支。若全在下半平面，
    /// 则回绕到环尾。正 x 整组（含按曲率排列的同切分支）也在西向之前。
    pub(crate) fn west_predecessor(&self, vertex: usize, cmp: &mut Comparison<'_, '_>) -> Result<usize> {
        let ring = self.outgoing(vertex).ok_or_else(invalid)?;
        let mut predecessor = *ring.last().ok_or_else(invalid)?;
        let point = self.events().point(vertex).ok_or_else(invalid)?;
        cmp.with_point(&point, |point, cmp| {
            for &half_edge in ring {
                observe(cmp.cancel)?;
                if outgoing_germ(self.events(), half_edge)?.lower_half(point, cmp)? {
                    break;
                }
                predecessor = half_edge;
            }
            Ok(predecessor)
        })
    }
}

/// 计数、前缀和及反向填充使用同一列行界；完成时恢复 CSR 的头尾边界。
/// 每条原子边的两端各占一个出边记录。由预检的半边总数界限保障计数与编号可表示。
fn register_outgoing(
    events: &EventMerge<'_, '_, '_, '_, '_>,
    offsets: &mut [usize],
    outgoing: &mut [usize],
    cancel: CancellationToken<'_>,
) -> Result<()> {
    for offset in offsets.iter_mut() {
        observe(cancel)?;
        *offset = 0;
    }
    for atom in 0..events.edge_count() {
        observe(cancel)?;
        let [start, end] = events.edge(atom).ok_or_else(invalid)?.endpoints();
        if start == end || start >= events.point_count() || end >= events.point_count() {
            return Err(invalid());
        }
        offsets[start + 1] += 1;
        offsets[end + 1] += 1;
    }
    let mut prefix = 0;
    for end in offsets.iter_mut().skip(1) {
        observe(cancel)?;
        prefix += *end;
        *end = prefix;
    }
    for atom in 0..events.edge_count() {
        observe(cancel)?;
        let endpoints = events.edge(atom).ok_or_else(invalid)?.endpoints();
        for (direction, vertex) in endpoints.into_iter().enumerate() {
            let cursor = &mut offsets[vertex + 1];
            *cursor -= 1;
            outgoing[*cursor] = 2 * atom + direction;
        }
    }
    for vertex in 0..events.point_count() {
        observe(cancel)?;
        offsets[vertex] = offsets[vertex + 1];
    }
    offsets[events.point_count()] = outgoing.len();
    Ok(())
}

/// 行的所有出边共享精确起点。构造无理点的受检二次视图只在每行执行一次。
fn sort_ring(
    events: &EventMerge<'_, '_, '_, '_, '_>,
    vertex: usize,
    ring: &mut [usize],
    affine: &mut [u32],
    limbs: usize,
    cmp: &mut Comparison<'_, '_>,
) -> Result<()> {
    let (x, y);
    let point = match events.point(vertex).ok_or_else(invalid)? {
        FragmentIntersectionPoint::Input(point) => point,
        FragmentIntersectionPoint::Constructed(point) => {
            x = view(point.x(), cmp.workspace, cmp.capacity, cmp.cancel)?;
            y = view(point.y(), cmp.workspace, cmp.capacity, cmp.cancel)?;
            PointInput { x: &x, y: &y }
        }
    };
    try_sort(ring, |&left, &right| {
        observe(cmp.cancel)?;
        let l = outgoing_germ(events, left)?;
        let r = outgoing_germ(events, right)?;
        let order = germ::compare(l, r, point, affine, limbs, cmp)?;
        if order == Ordering::Equal {
            // 完整归并应已将同一单侧几何分支归入同一原子边。
            return Err(invalid());
        }
        Ok(order)
    })
}

fn outgoing_germ<'a, 'n, 'd>(
    events: &EventMerge<'_, '_, 'a, 'n, 'd>,
    half_edge: usize,
) -> Result<Germ<'a, 'n, 'd>> {
    let atom = events.edge(half_edge / 2).ok_or_else(invalid)?;
    let fragment = events.source_fragment(atom.carrier_source()).ok_or_else(invalid)?;
    Ok(Germ { carrier: fragment.into(), reversed: half_edge % 2 != 0 })
}
