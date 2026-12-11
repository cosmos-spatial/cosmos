use super::{BoundaryEdge, Curve};
use crate::storage::{invariant_error, observe};
use cosmos_foundation::{CancellationToken, Result};

#[derive(Clone, Copy, Default)]
pub struct Endpoint {
    pub(super) code: usize,
}

/// @brief 以精确点连结候选曲段，去除同载体人工锚点，发出规范有向边。
/// @pre 每条待连结边的材料在左。端点、后继、标记缓冲由调用方计量并分别供给。
/// @return 若一顶点没有唯一入/出边，或其相邻材料不一致，拒绝本策略的退化输入。
/// @complexity E 条开区间边的端点排序 O(E log E)，闭环合并 O(E)，独占槽 O(E)。
pub fn connect_boundary(
    edges: &[BoundaryEdge], endpoints: &mut [Endpoint], next: &mut [usize], keep: &mut [u8],
    cancel: CancellationToken<'_>, mut emit: impl FnMut(BoundaryEdge) -> Result<()>,
) -> Result<bool> {
    if endpoints.len() / 2 != edges.len() || endpoints.len() % 2 != 0
        || next.len() != edges.len() || keep.len() != edges.len() { return Err(invariant_error()); }
    for (code, slot) in endpoints.iter_mut().enumerate() {
        observe(cancel)?;
        slot.code = code;
    }
    let point = |code: usize| edges[code / 2].vertices[code % 2];
    cosmos_intersection::try_sort(endpoints, |a, b| {
        observe(cancel)?;
        Ok(point(a.code).cmp(&point(b.code)).then_with(|| a.code.cmp(&b.code)))
    })?;
    for (i, pair) in endpoints.as_chunks::<2>().0.iter().enumerate() {
        observe(cancel)?;
        let [a, b] = pair.map(|e| e.code);
        if point(a) != point(b) || a % 2 == b % 2
            || endpoints.get(i * 2 + 2).is_some_and(|row| point(row.code) == point(b)) { return Ok(false); }
        let (incoming, outgoing) = if a % 2 == 1 { (a / 2, b / 2) } else { (b / 2, a / 2) };
        if edges[incoming].left != edges[outgoing].left || edges[incoming].right != edges[outgoing].right {
            return Ok(false);
        }
        next[incoming] = outgoing;
        keep[outgoing] = u8::from(!edges[incoming].continues(edges[outgoing]));
    }
    for first in 0..edges.len() {
        observe(cancel)?;
        if keep[first] & 2 != 0 { continue; }
        let (mut index, mut marked) = (first, false);
        loop {
            observe(cancel)?;
            marked |= keep[index] & 1 != 0;
            keep[index] |= 2;
            index = next[index];
            if index == first { break; }
        }
        if !marked {
            if !matches!(edges[first].curve, Curve::Circle(_)) { return Ok(false); }
            loop {
                observe(cancel)?;
                // 全圆保留两个横极值，其余同载体的切分点都不进入规范输出。
                if edges[index].vertices[0].side == 0 { keep[index] |= 1; }
                index = next[index];
                if index == first { break; }
            }
        }
    }
    for (first, edge) in edges.iter().enumerate() {
        observe(cancel)?;
        if keep[first] & 1 == 0 { continue; }
        let (mut index, mut canonical) = (first, *edge);
        while keep[next[index]] & 1 == 0 {
            observe(cancel)?;
            index = next[index];
            if index == first { return Err(invariant_error()); }
        }
        canonical.vertices[1] = edges[index].vertices[1];
        if canonical.vertices[0] == canonical.vertices[1] { return Ok(false); }
        emit(canonical)?;
    }
    Ok(true)
}
