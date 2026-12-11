use crate::storage::{UNSET, index, invariant_error, observe, slot};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArrangementMaterial, MaterialMember};
use MaterialMember::{Inside, Outside};

/// 复用真面的全部边界周期扫描对侧面。每个面恰入队一次，同成员开边
/// 允许跨越辅助划分。仅共享顶点的面不进入彼此的邻接集合。
pub(crate) fn label_faces(
    material: &ArrangementMaterial<'_, '_, '_, '_, '_, '_>,
    labels: &mut [u64],
    queue: &mut [u64],
    cancel: CancellationToken<'_>,
) -> Result<(usize, usize)> {
    for label in labels.iter_mut() {
        observe(cancel)?;
        *label = UNSET;
    }
    let unbounded = material.faces().unbounded_face();
    flood(material, labels, queue, unbounded, 0, Outside, cancel)?;
    let mut count = 1;
    let mut interior_end = 1;
    for member in [Inside, Outside] {
        for face in 0..labels.len() {
            observe(cancel)?;
            if labels[face] == UNSET && material.member(face) == Some(member) {
                flood(material, labels, queue, face, slot(count)?, member, cancel)?;
                count += 1;
            }
        }
        if member == Inside {
            interior_end = count;
        }
    }
    Ok((interior_end, count))
}

fn flood(
    material: &ArrangementMaterial<'_, '_, '_, '_, '_, '_>,
    labels: &mut [u64],
    queue: &mut [u64],
    seed: usize,
    label: u64,
    member: MaterialMember,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let faces = material.faces();
    let skeleton = faces.components();
    *labels.get_mut(seed).ok_or_else(invariant_error)? = label;
    *queue.first_mut().ok_or_else(invariant_error)? = slot(seed)?;
    let mut read = 0;
    let mut written = 1;
    while read < written {
        observe(cancel)?;
        let face = index(queue[read])?;
        read += 1;
        let cycles = faces.face_boundaries(face).ok_or_else(invariant_error)?;
        for cycle in cycles {
            observe(cancel)?;
            let halves = skeleton.boundary_cycle(cycle).ok_or_else(invariant_error)?;
            for half in halves {
                observe(cancel)?;
                let [_, next] = faces.half_edge_faces(half).ok_or_else(invariant_error)?;
                if labels[next] == UNSET && material.member(next) == Some(member) {
                    *queue.get_mut(written).ok_or_else(invariant_error)? = slot(next)?;
                    labels[next] = label;
                    written += 1;
                }
            }
        }
    }
    Ok(())
}
