use crate::{observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_pointset_checker::{Point, PointSet};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use cosmos_triangulation::{Candidate, CandidateEdge, CandidateTriangle, MeshDimension, NONE, incircle, orientation};
use core::mem::size_of;

pub(super) fn sites(candidate: &Candidate<'_>, input: &PointSet, cancel: CancellationToken<'_>) -> Result<MeshDimension> {
    let points = candidate.points.as_slice();
    require(points.len() as u64 == input.len())?;
    for (&candidate, original) in points.iter().zip(input.iter()) {
        observe(cancel)?;
        require(candidate == original)?;
    }
    Ok(match points {
        [] => MeshDimension::Empty,
        [_] => MeshDimension::Point,
        [a, inner @ .., b] => {
            for &p in inner {
                observe(cancel)?;
                if orientation(*a, p, *b) != 0 { return Ok(MeshDimension::Area); }
            }
            MeshDimension::Line
        }
    })
}

/// @brief 核实输入凸包上整个正向覆盖、回邻和自由边的局部空圆条件。
/// @note 内边反向抵消，正向三角形之和在任何离边点等于边界绕数 0 或 1，因而
/// 各面内部互斥且完整覆盖。边键唯一性、引用回邻和所有站点入网另外核实，避免裂缝与重复边。
/// @complexity N 站点、E 边、T 三角形，O(N+T+E log E) 次操作和 O(N+E) 暂存。
pub(super) fn verify(
    mesh: &Candidate<'_>, dimension: MeshDimension, ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<()> {
    require(mesh.dimension == dimension)?;
    let points = mesh.points.as_slice();
    let edges = mesh.edges.as_slice();
    let triangles = mesh.triangles.as_slice();
    if dimension != MeshDimension::Area {
        require(triangles.is_empty() && edges.len() == points.len().saturating_sub(1))?;
        for (i, edge) in edges.iter().enumerate() {
            observe(cancel)?;
            require(edge.vertices == [i as u32, i as u32 + 1] && edge.faces == [NONE; 2] && edge.source == NONE && !edge.material_left)?;
        }
        return Ok(());
    }
    let mut boundary = BudgetedScratch::try_allocate_filled(ledger, points.len(), NONE, cancel)?;
    let mut used = BudgetedScratch::try_allocate_filled(ledger, points.len(), 0u8, cancel)?;
    let mut keys = BudgetedScratch::try_allocate(ledger, edges.len())?;
    for (id, edge) in edges.iter().enumerate() {
        observe(cancel)?;
        let [a, b] = edge.vertices;
        require(a != b && (a as usize) < points.len() && (b as usize) < points.len())?;
        keys.push([a.min(b), a.max(b)])?;
        used.as_mut_slice()[a as usize] = 1;
        used.as_mut_slice()[b as usize] = 1;
        let [left, right] = edge.faces;
        require(left != right)?;
        let left_opposite = face_opposite(triangles, left, id as u32, [a, b])?;
        let right_opposite = face_opposite(triangles, right, id as u32, [b, a])?;
        if let (Some(c), Some(d)) = (left_opposite, right_opposite) {
            if edge.source == NONE {
                let [a, b, c, d] = [a, b, c, d].map(|v| points.get(v as usize).copied());
                let (Some(a), Some(b), Some(c), Some(d)) = (a, b, c, d) else { return Err(rejected()); };
                require(incircle(a, b, c, d) <= 0)?;
            }
        } else {
            let [from, to] = if right == NONE { [a, b] } else { [b, a] };
            let dest = &mut boundary.as_mut_slice()[from as usize];
            require(*dest == NONE)?;
            *dest = to;
        }
    }
    for &mark in used.as_slice() {
        observe(cancel)?;
        require(mark == 1)?;
    }
    cosmos_intersection::try_sort(keys.as_mut_slice(), |a: &[u32; 2], b| { observe(cancel)?; Ok(a.cmp(b)) })?;
    for pair in keys.as_slice().windows(2) {
        observe(cancel)?;
        require(pair[0] != pair[1])?;
    }
    for (id, triangle) in triangles.iter().enumerate() {
        observe(cancel)?;
        let [a, b, c] = triangle.vertices.map(|v| points.get(v as usize).copied());
        let (Some(a), Some(b), Some(c)) = (a, b, c) else { return Err(rejected()); };
        require(orientation(a, b, c) > 0)?;
        for side in 0..3 {
            let edge = edges.get(triangle.edges[side] as usize).ok_or_else(rejected)?;
            let endpoints = [triangle.vertices[side], triangle.vertices[(side + 1) % 3]];
            let pos = usize::from(edge.vertices != endpoints);
            require(edge.faces[pos] == id as u32 && (pos == 0 || edge.vertices == [endpoints[1], endpoints[0]]))?;
        }
    }
    crate::hull::verify(boundary.as_slice(), points, ledger, cancel)
}

fn face_opposite(triangles: &[CandidateTriangle], face: u32, edge: u32, [a, b]: [u32; 2]) -> Result<Option<u32>> {
    if face == NONE { return Ok(None); }
    let t = triangles.get(face as usize).ok_or_else(rejected)?;
    let side = t.edges.iter().position(|&actual| actual == edge).ok_or_else(rejected)?;
    require(t.vertices[side] == a && t.vertices[(side + 1) % 3] == b)?;
    Ok(Some(t.vertices[(side + 2) % 3]))
}

pub(super) fn control_bytes() -> u64 {
    (size_of::<([BudgetedScratch<'_, u32>; 16], [CandidateEdge; 8], [CandidateTriangle; 8], [Point; 18], [usize; 45], [i128; 18])>() + 32 * size_of::<[usize; 16]>()) as u64
}
