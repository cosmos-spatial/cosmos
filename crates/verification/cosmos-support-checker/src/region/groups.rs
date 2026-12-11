use super::{
    topology::{EMPTY, clear},
    union_find::UnionFind,
};
use crate::error::{observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::ArrangementFaces;

/// @brief 按已核几何链接验证周期类、唯一外部及每条半边的真实面引用。
/// @pre 周期与骨架的局部拓扑已核对，每个分量的链接由独立见证核验得到。
/// @post 声明全局面和链接图的连通类严格双射，而不仅检查每个链接两端同标签。
/// @complexity R 周期、C 分量、F 面、H 半边，O((R+C)log(R+2)+F+H) 时间和 O(R+F) 控制槽。
pub(super) fn verify(
    faces: &ArrangementFaces<'_, '_, '_, '_, '_>,
    links: &[u64],
    work: &mut [u64],
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let s = faces.components();
    let omega = s.cycle_count();
    let n = omega + 1;
    let (parent, work) = work.split_at_mut(n);
    let (weight, work) = work.split_at_mut(n);
    let (root_labels, work) = work.split_at_mut(n);
    let (label_roots, seen) = work.split_at_mut(faces.face_count());
    let mut forest = UnionFind::new(parent, weight, cancel)?;
    for (&to, component) in links.iter().zip(s.components()) {
        observe(cancel)?;
        require(component.exterior_cycle < omega && to <= omega as u64)?;
        require(forest.root(component.exterior_cycle) != forest.root(to as usize))?;
        forest.join(component.exterior_cycle, to as usize);
    }
    let unbounded = faces.unbounded_face();
    verify_labels(
        &forest,
        omega,
        unbounded,
        root_labels,
        label_roots,
        |cycle| faces.cycle_face(cycle),
        cancel,
    )?;
    clear(seen, cancel)?;
    for face in 0..faces.face_count() {
        observe(cancel)?;
        let mut boundaries = faces.face_boundaries(face).ok_or_else(rejected)?;
        while let Some(cycle) = boundaries.checked_next()? {
            observe(cancel)?;
            let slot = seen.get_mut(cycle).ok_or_else(rejected)?;
            require(*slot == EMPTY && faces.cycle_face(cycle) == Some(face))?;
            *slot = face as u64;
        }
    }
    for &slot in seen.iter() {
        observe(cancel)?;
        require(slot != EMPTY)?;
    }
    for half in 0..s.half_edge_count() {
        observe(cancel)?;
        let row = s.half_edge(half).ok_or_else(rejected)?;
        let opposite = s.half_edge(row.twin).ok_or_else(rejected)?;
        require(row.right_cycle == opposite.left_cycle)?;
        let left = faces.cycle_face(row.left_cycle).ok_or_else(rejected)?;
        let right = faces.cycle_face(opposite.left_cycle).ok_or_else(rejected)?;
        require(faces.half_edge_faces(half) == Some([left, right]))?;
    }
    Ok(())
}

fn verify_labels(
    forest: &UnionFind<'_>,
    omega: usize,
    unbounded: usize,
    root_labels: &mut [u64],
    label_roots: &mut [u64],
    mut candidate: impl FnMut(usize) -> Option<usize>,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    clear(root_labels, cancel)?;
    clear(label_roots, cancel)?;
    for cycle in 0..=omega {
        observe(cancel)?;
        let face = if cycle == omega {
            unbounded
        } else {
            candidate(cycle).ok_or_else(rejected)?
        };
        let root = forest.root(cycle);
        let label = label_roots.get_mut(face).ok_or_else(rejected)?;
        if root_labels[root] == EMPTY && *label == EMPTY {
            root_labels[root] = face as u64;
            *label = root as u64;
        } else {
            require(root_labels[root] == face as u64 && *label == root as u64)?;
        }
    }
    for &root in label_roots.iter() {
        observe(cancel)?;
        require(root != EMPTY)?;
    }
    Ok(())
}
