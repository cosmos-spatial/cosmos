use crate::{error::{observe, rejected, require}, source::{Source, UNSET, index, slot}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::MaterialMember::{Inside, Outside};
use cosmos_region_boundary::RegionComponentKind::{Exterior, Hole, Interior};

/// 仅在两个同成员真面之间存在开边时连接。按树大小合并使树深至多 log F。
/// 完成后每个真面直接记录其根，并核对根与候选稳定标签的双射及真实种类。
pub(super) fn verify_faces(
    source: &Source<'_, '_, '_>,
    parent: &mut [u64],
    root_labels: &mut [u64],
    label_roots: &mut [u64],
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let material = source.material;
    let faces = material.faces();
    let candidate = source.candidate;
    for (face, entry) in parent.iter_mut().enumerate() {
        observe(cancel)?;
        *entry = slot(face)?;
        root_labels[face] = 1;
        label_roots[face] = UNSET;
    }
    for half in (0..faces.components().half_edge_count()).step_by(2) {
        observe(cancel)?;
        let [left, right] = faces.half_edge_faces(half).ok_or_else(rejected)?;
        if material.member(left) == material.member(right) {
            let (mut large, mut small) = (root(parent, left)?, root(parent, right)?);
            if large != small {
                if root_labels[large] < root_labels[small] {
                    core::mem::swap(&mut large, &mut small);
                }
                parent[small] = slot(large)?;
                root_labels[large] += root_labels[small];
            }
        }
    }
    let unbounded = root(parent, faces.unbounded_face())?;
    for label in root_labels.iter_mut() {
        observe(cancel)?;
        *label = UNSET;
    }
    for face in 0..parent.len() {
        observe(cancel)?;
        let root = root(parent, face)?;
        let root_slot = slot(root)?;
        parent[face] = root_slot;
        let label = source.boundary.face_component(face).ok_or_else(rejected)?;
        let stable = candidate.stable_component(label).ok_or_else(rejected)?;
        let record = candidate.component(stable).ok_or_else(rejected)?;
        let kind = match (material.member(face).ok_or_else(rejected)?, root == unbounded) {
            (Outside, true) => Exterior,
            (Outside, false) => Hole,
            (Inside, false) => Interior,
            (Inside, true) => return Err(rejected()),
        };
        require((stable == 0) == (root == unbounded) && record.kind == kind)?;
        let stable_slot = slot(stable)?;
        require(root_labels[root] == UNSET || root_labels[root] == stable_slot)?;
        require(label_roots[stable] == UNSET || label_roots[stable] == root_slot)?;
        root_labels[root] = stable_slot;
        label_roots[stable] = root_slot;
    }
    for &root in &label_roots[..candidate.component_count()] {
        observe(cancel)?;
        require(root != UNSET)?;
    }
    Ok(())
}

fn root(parent: &[u64], mut face: usize) -> Result<usize> {
    loop {
        let next = index(parent[face])?;
        if face == next {
            return Ok(face);
        }
        face = next;
    }
}

/// 按种类核对严格成员顺序、反向归属和总量。每个成员只可能出现在其真归属组，
/// 组内严格递增排除重复，已核对的游走和边数给出完备性。O(F+W+E) 时间，常量暂存。
pub(super) fn verify_members(source: &Source<'_, '_, '_>, cancel: CancellationToken<'_>) -> Result<()> {
    let candidate = source.candidate;
    let mut remaining_walks = candidate.walk_count();
    let mut remaining_edges = candidate.edge_count();
    let mut previous_interior = None;
    let mut previous_hole = None;
    for component in 0..candidate.component_count() {
        observe(cancel)?;
        let record = candidate.component(component).ok_or_else(rejected)?;
        require(component == 0 || record.member_count != 0)?;
        let remaining = if record.kind == Interior { &mut remaining_walks } else { &mut remaining_edges };
        *remaining = remaining.checked_sub(record.member_count).ok_or_else(rejected)?;
        let mut previous = None;
        for position in 0..record.member_count {
            observe(cancel)?;
            let member = candidate.component_member(component, position).ok_or_else(rejected)?;
            require(previous.is_none_or(|last| last < member))?;
            let reverse = match record.kind {
                Interior => candidate.walk(member).ok_or_else(rejected)?.left_component,
                Exterior | Hole => candidate.edge(member).ok_or_else(rejected)?.right_component,
            };
            require(reverse == component)?;
            if position == 0 {
                match record.kind {
                    Exterior => {}
                    Interior => {
                        require(previous_hole.is_none())?;
                        require(previous_interior.is_none_or(|last| last < member))?;
                        previous_interior = Some(member);
                    }
                    Hole => {
                        require(previous_hole.is_none_or(|last| last < member))?;
                        previous_hole = Some(member);
                    }
                }
            }
            previous = Some(member);
        }
    }
    require(remaining_walks == 0 && remaining_edges == 0)
}
