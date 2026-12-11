use crate::{error::{observe, rejected, require}, source::{Source, UNSET, index, slot}};
use cosmos_foundation::{CancellationToken, Result};

/// 核对来源游走目录的完整范围，并直接用真实扇区后继检验每个计算周期。
/// 分块已证明每个来源子边唯一归属。O(B+W) 时间，O(1) 控制空间。
pub(super) fn verify_source_walks(source: &Source<'_, '_, '_>, next: &[u64], cancel: CancellationToken<'_>) -> Result<()> {
    let partition = source.partition;
    let boundary = source.boundary;
    let mut raw_cursor = 0;
    let mut part_cursor = 0;
    for walk in 0..partition.walk_count() {
        observe(cancel)?;
        let raw = boundary.walk(walk).ok_or_else(rejected)?;
        let part = partition.walk(walk).ok_or_else(rejected)?;
        require(raw.edges.start == raw_cursor && !raw.edges.is_empty()
            && raw.edges.end <= boundary.boundary_edge_count())?;
        require(part.edges.start == part_cursor && !part.edges.is_empty() && part.edges.end <= partition.edge_count())?;
        raw_cursor = raw.edges.end;
        part_cursor = part.edges.end;
        let first = boundary.boundary_edge(raw.edges.start).ok_or_else(rejected)?;
        let mut expected = first.half_edge;
        for edge in raw.edges {
            observe(cancel)?;
            let current = boundary.boundary_edge(edge).ok_or_else(rejected)?;
            require(current.half_edge == expected && current.left_component == raw.left_component)?;
            expected = index(*next.get(current.half_edge / 2).ok_or_else(rejected)?)?;
        }
        require(expected == first.half_edge)?;
    }
    require(raw_cursor == boundary.boundary_edge_count() && part_cursor == partition.edge_count())
}

/// 引用构成互斥且完备的周期。独立几何序确定后，唯一最小边即一条周期的规范起点。
/// 不同游走首边互异，按首边的严格顺序即按完整游走键排序。O(W+E) 时间。
pub(super) fn verify_walks(source: &Source<'_, '_, '_>, seen: &mut [u64], cancel: CancellationToken<'_>) -> Result<()> {
    let candidate = source.candidate;
    for entry in seen.iter_mut() {
        observe(cancel)?;
        *entry = UNSET;
    }
    let mut previous_first = None;
    let mut remaining = candidate.edge_count();
    for walk in 0..candidate.walk_count() {
        observe(cancel)?;
        let record = candidate.walk(walk).ok_or_else(rejected)?;
        let original = candidate.source_walk(walk).ok_or_else(rejected)?;
        let part = source.partition.walk(original).ok_or_else(rejected)?;
        require(record.edge_count == part.edges.len() && record.edge_count != 0)?;
        remaining = remaining.checked_sub(record.edge_count).ok_or_else(rejected)?;
        let first = candidate.walk_edge(walk, 0).ok_or_else(rejected)?;
        require(previous_first.is_none_or(|last| last < first))?;
        previous_first = Some(first);
        let mut expected = first;
        for position in 0..record.edge_count {
            observe(cancel)?;
            let member = candidate.walk_edge(walk, position).ok_or_else(rejected)?;
            require(member >= first && member == expected)?;
            let mark = seen.get_mut(member).ok_or_else(rejected)?;
            require(*mark == UNSET)?;
            *mark = slot(walk)?;
            let edge = candidate.edge(member).ok_or_else(rejected)?;
            let local = candidate.source_edge(member).ok_or_else(rejected)?;
            require(edge.walk == walk && edge.left_component == record.left_component && part.edges.contains(&local))?;
            expected = edge.successor;
        }
        require(expected == first)?;
    }
    require(remaining == 0)
}
