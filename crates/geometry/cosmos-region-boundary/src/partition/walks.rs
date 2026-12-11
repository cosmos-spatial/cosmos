use super::incidence::REQUIRED;
use crate::{
    ArrangementRegionBoundary,
    storage::{index, invariant_error, observe, slot},
};
use cosmos_foundation::{CancellationToken, Result};

/// 保留点使用临时标记表回填本批稠密编号。编号按细分次序产生。
pub(super) fn number_vertices(
    marks: &mut [u64],
    vertices: &mut [u64],
    cancel: CancellationToken<'_>,
) -> Result<usize> {
    let mut written = 0;
    for (vertex, mark) in marks.iter_mut().enumerate() {
        observe(cancel)?;
        if *mark == REQUIRED {
            *vertices.get_mut(written).ok_or_else(invariant_error)? = slot(vertex)?;
            *mark = slot(written)?;
            written += 1;
        }
    }
    Ok(written)
}

/// 沿已检后继闭游走，在每个保留点断开。仅重新选择游走起点，来源索引以原
/// 有向子边的完整顺序记录。同一规范边内的相邻子边共享普通点、载体和两侧分量。
pub(super) fn write_walks(
    boundary: &ArrangementRegionBoundary<'_, '_, '_, '_, '_, '_, '_, '_, '_>,
    marks: &[u64],
    edges: &mut [[u64; 3]],
    pieces: &mut [u64],
    walks: &mut [u64],
    cancel: CancellationToken<'_>,
) -> Result<usize> {
    let mut edge_count = 0;
    let mut piece_count = 0;
    for (walk, start) in walks.iter_mut().enumerate() {
        observe(cancel)?;
        let range = boundary.walk(walk).ok_or_else(invariant_error)?.edges;
        *start = slot(edge_count)?;
        let first = find_start(boundary, marks, range.clone(), cancel)?;
        let mut block = None;
        for i in (first..range.end).chain(range.start..first) {
            observe(cancel)?;
            let edge = boundary.boundary_edge(i).ok_or_else(invariant_error)?;
            let [from, to] = edge.endpoints.map(|vertex| marks[vertex]);
            let sides = [edge.left_component, edge.right_component];
            let (origin, first_piece, block_sides) = *block.get_or_insert((from, piece_count, sides));
            if origin >= REQUIRED || block_sides != sides {
                return Err(invariant_error());
            }
            *pieces.get_mut(piece_count).ok_or_else(invariant_error)? = slot(i)?;
            piece_count += 1;
            if to < REQUIRED {
                if origin == to {
                    return Err(invariant_error());
                }
                *edges.get_mut(edge_count).ok_or_else(invariant_error)? = [origin, to, slot(first_piece)?];
                edge_count += 1;
                block = None;
            }
        }
        if block.is_some() || edge_count == index(*start)? {
            return Err(invariant_error());
        }
    }
    if piece_count != pieces.len() {
        return Err(invariant_error());
    }
    Ok(edge_count)
}

fn find_start(
    boundary: &ArrangementRegionBoundary<'_, '_, '_, '_, '_, '_, '_, '_, '_>,
    marks: &[u64],
    range: core::ops::Range<usize>,
    cancel: CancellationToken<'_>,
) -> Result<usize> {
    for i in range {
        observe(cancel)?;
        let [from, _] = boundary.boundary_edge(i).ok_or_else(invariant_error)?.endpoints;
        if marks[from] < REQUIRED {
            return Ok(i);
        }
    }
    Err(invariant_error())
}
