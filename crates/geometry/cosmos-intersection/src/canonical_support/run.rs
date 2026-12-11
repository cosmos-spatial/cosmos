use super::{
    pieces,
    result::{CanonicalSupport, compare_key_carriers},
    storage::{CanonicalEdgeSlot, CanonicalPointSlot, CanonicalSupportStorage, SupportPieceSlot},
};
use crate::{
    CompleteEventMerge, EventMerge,
    event_merge::{compare::Comparison, sort::try_sort},
    overlap_preflight::{invalid, observe},
};
use cosmos_foundation::{CancellationToken, Result};
use core::cmp::Ordering;

impl<'b, 'o, 'a, 'n, 'd> CompleteEventMerge<'b, 'o, 'a, 'n, 'd> {
    /// @brief 将完整同批事件派生为 DR-6 的闭片段与必要顶点。
    /// @pre 各槽独占且完整初始化，容量由本批 `canonical_support_capacity` 取得。
    /// @post 几何按完整无向键排序，同载体普通点只在来源子区间中保留。
    /// 活结果借原子归并与已用点、边、子区间和锚点幅值，原子排序及工作区可复用。
    /// @complexity V 点、E 原子边、C 不同圆载体，N=V+E+C，时间
    /// O(N log(N+1) L³)，L 为分量位许可。使用 O(N) 控制槽、O((C+1)L) 位幅值。
    /// @warning 短槽、精确算术失败、容量溢出及取消均无成功视图。
    /// @thread_safety 无分配或共享写状态。每组工作与结果存储只供一次活动调用。
    pub fn canonical_support<'s, 'w, 'anchor>(
        &'s self,
        storage: CanonicalSupportStorage<'s, 'w, 'anchor>,
        cancel: CancellationToken<'_>,
    ) -> Result<CanonicalSupport<'s, 'a, 'n, 'd>>
    where
        'b: 's,
        'o: 's,
        'anchor: 's,
    {
        observe(cancel)?;
        let capacity = self.canonical_support_capacity()?;
        let CanonicalSupportStorage {
            points, vertex_order, edges, pieces, atom_order, workspace, anchor_amplitudes,
        } = storage;
        let points = points.get_mut(..capacity.point_slots()).ok_or_else(invalid)?;
        let vertex_order = vertex_order.get_mut(..capacity.vertex_order_slots()).ok_or_else(invalid)?;
        let edges = edges.get_mut(..capacity.edge_slots()).ok_or_else(invalid)?;
        let pieces = pieces.get_mut(..capacity.piece_slots()).ok_or_else(invalid)?;
        let atom_order = atom_order.get_mut(..capacity.atom_order_slots()).ok_or_else(invalid)?;
        let workspace = workspace.get_mut(..capacity.workspace_layout().capacity()).ok_or_else(invalid)?;
        let amplitudes = anchor_amplitudes
            .get_mut(..capacity.anchor_amplitudes_layout().capacity()).ok_or_else(invalid)?;
        let mut cmp = Comparison { workspace, capacity: &capacity.compare, cancel };
        let events = self.events();
        for slot in points.iter_mut() {
            observe(cancel)?;
            *slot = CanonicalPointSlot::default();
        }
        pieces::mark_junctions(events, points, &cmp)?;
        let (point_count, piece_count) =
            pieces::build(events, points, atom_order, pieces, amplitudes, &capacity, &mut cmp)?;
        let points = &mut points[..point_count];
        let pieces = &pieces[..piece_count];
        let vertex_count = rank_vertices(events, points, vertex_order, &mut cmp)?;
        let edge_count = emit_edges(events, points, pieces, edges, &mut cmp)?;
        observe(cancel)?;
        Ok(CanonicalSupport {
            events,
            points,
            vertices: &vertex_order[..vertex_count],
            edges: &edges[..edge_count],
            pieces,
            point_bits: capacity.compare.input_max_bits(),
        })
    }
}

/// 必要点用精确位置全序密排。同值事件点在上游已归并，新增锚点严格在原子内部。
fn rank_vertices(
    events: &EventMerge<'_, '_, '_, '_, '_>,
    points: &mut [CanonicalPointSlot<'_>],
    output: &mut [usize],
    cmp: &mut Comparison<'_, '_>,
) -> Result<usize> {
    let mut count = 0;
    for (i, slot) in points.iter().enumerate() {
        observe(cmp.cancel)?;
        if slot.required() {
            output[count] = i;
            count += 1;
        }
    }
    let vertices = &mut output[..count];
    try_sort(vertices, |&l, &r| {
        observe(cmp.cancel)?;
        cmp.points(
            pieces::point(events, points, l).ok_or_else(invalid)?,
            pieces::point(events, points, r).ok_or_else(invalid)?,
            None,
        )
    })?;
    for (rank, &raw) in vertices.iter().enumerate() {
        observe(cmp.cancel)?;
        points[raw].rank = rank;
    }
    Ok(count)
}

/// 同载体子区间越过普通点时接续。输出区间两端必留，闭包仍由精确载体和真实区间确定。
fn emit_edges(
    events: &EventMerge<'_, '_, '_, '_, '_>,
    points: &[CanonicalPointSlot<'_>],
    pieces: &[SupportPieceSlot],
    edges: &mut [CanonicalEdgeSlot],
    cmp: &mut Comparison<'_, '_>,
) -> Result<usize> {
    let mut first = 0;
    let mut count = 0;
    while let Some(piece) = pieces.get(first) {
        observe(cmp.cancel)?;
        let start = piece.endpoints[0];
        let carrier = events.edge(piece.atom).ok_or_else(invalid)?.carrier_source();
        let mut end = first + 1;
        while !points[pieces[end - 1].endpoints[1]].required() {
            observe(cmp.cancel)?;
            let next = pieces.get(end).ok_or_else(invalid)?;
            if events.edge(next.atom).ok_or_else(invalid)?.carrier_source() != carrier
                || next.endpoints[0] != pieces[end - 1].endpoints[1]
            {
                return Err(invalid());
            }
            end += 1;
        }
        let last = pieces[end - 1].endpoints[1];
        if start == last || !points[start].required() {
            return Err(invalid());
        }
        edges[count] = CanonicalEdgeSlot {
            endpoints: [points[start].rank, points[last].rank],
            carrier,
            first_piece: first,
            end_piece: end,
        };
        count += 1;
        first = end;
    }
    try_sort(&mut edges[..count], |l, r| {
        observe(cmp.cancel)?;
        let order = if l.carrier == r.carrier {
            Ordering::Equal
        } else {
            compare_key_carriers(events, l.carrier, events, r.carrier, cmp)?
        };
        Ok(order.then_with(|| l.endpoints.cmp(&r.endpoints)))
    })?;
    Ok(count)
}
