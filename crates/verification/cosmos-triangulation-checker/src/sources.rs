use crate::{observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_pointset_checker::Point;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use cosmos_triangulation::{Candidate, CandidateEdge, CdtInput, NONE, point_key};
use core::mem::size_of;

/// @brief 核实候选每条约束与输入原边一一对应，并核对两侧材料标签。
/// @note 先独立核真三角网，再由每条实际外环和孔边的有向分界证明材料绕数恰为 0/1。
/// 孔嵌套或在外环之外时至少一条原边无法满足两侧材料合同。候选的洪泛过程不作检查依据。
pub(super) fn verify<'l>(mesh: &Candidate<'_>, input: CdtInput<'_>, count: usize, ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>) -> Result<BudgetedScratch<'l, [u32;3]>> {
    let points = mesh.points.as_slice();
    let edges = mesh.edges.as_slice();
    let triangles = mesh.triangles.as_slice();
    require(points.len() == count && !triangles.is_empty())?;
    for pair in points.windows(2) {
        observe(cancel)?;
        require(point_key(pair[0]) < point_key(pair[1]))?;
    }
    let mut by_source = BudgetedScratch::try_allocate_filled(ledger, count, NONE, cancel)?;
    for (id, edge) in edges.iter().enumerate() {
        observe(cancel)?;
        let [left,right] = edge.faces.map(|id| id != NONE && triangles[id as usize].material);
        if edge.source == NONE {
            require(left == right && !edge.material_left)?;
        } else {
            let row = by_source.as_mut_slice().get_mut(edge.source as usize).ok_or_else(rejected)?;
            require(*row == NONE && left != right && left == edge.material_left)?;
            *row = id as u32;
        }
    }
    let mut sites = BudgetedScratch::try_allocate_filled(ledger, count, 0u8, cancel)?;
    let mut ids = BudgetedScratch::try_allocate(ledger, count)?;
    let mut expected_triangles = count - 2;
    for (ring_id, ring) in input.rings().enumerate() {
        observe(cancel)?;
        let direction = signed_area(ring, cancel)?;
        let forward = (direction > 0) == (ring_id == 0);
        expected_triangles += 2 * usize::from(ring_id != 0);
        for (local_id, &a) in ring.iter().enumerate() {
            observe(cancel)?;
            let edge_id = *by_source.as_slice().get(ids.as_slice().len()).ok_or_else(rejected)?;
            let edge = edges.get(edge_id as usize).ok_or_else(rejected)?;
            let actual = edge.vertices.map(|p| points[p as usize]);
            let start = usize::from(forward != edge.material_left);
            require(actual[start] == a && actual[1 - start] == ring[(local_id + 1)%ring.len()])?;
            let mark = &mut sites.as_mut_slice()[edge.vertices[start] as usize];
            require(*mark == 0)?;
            *mark = 1;
            // start 已与原轮廓端点独立对照，同时携带原遍历相对冻结边的方向。
            ids.push([ring_id as u32, local_id as u32, start as u32])?;
        }
    }
    let mut material = 0;
    for t in triangles {
        observe(cancel)?;
        material += usize::from(t.material);
    }
    require(ids.as_slice().len() == count && material == expected_triangles)?;
    Ok(ids)
}

fn signed_area(ring: &[Point], cancel: CancellationToken<'_>) -> Result<i128> {
    let mut current = *ring.last().ok_or_else(rejected)?;
    let mut sum = 0;
    for &next in ring {
        observe(cancel)?;
        sum += i128::from(current.x()) * i128::from(next.y()) - i128::from(current.y()) * i128::from(next.x());
        current = next;
    }
    require(sum != 0)?;
    Ok(sum)
}

pub(super) fn control_bytes() -> u64 {
    size_of::<([CdtInput<'_>; 8], [BudgetedScratch<'_, [u32;3]>; 8], [CandidateEdge; 10], [u32; 45], [usize; 32], [i128; 12], [Point; 18])>() as u64
}
