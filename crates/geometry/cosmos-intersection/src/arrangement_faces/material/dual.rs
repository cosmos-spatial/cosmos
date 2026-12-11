use super::super::ArrangementFaces;
use crate::overlap_preflight::{invalid, observe};
use cosmos_foundation::{CancellationToken, Result};

/// 同一真面批次内对偶生成树的独占槽。半边沿当前父面的左边界指向孩子的真面。
#[derive(Clone, Copy, Default)]
pub struct MaterialDualNode {
    parent: Option<(usize, usize)>,
    first: Option<usize>,
    next: Option<usize>,
}

/// @brief 从外部构造真面对偶生成树，迭代遍历每条树边和全部真面。
/// @pre slots 和 queue 已按实际真面数预备并登记。所有编号在 faces 内解释。
/// @post 根先访问且无半边。进入孩子和返回父面分别带同一半边及 true、false。
/// 消费者先应用全部角色变化再判定孩子。返回时角色状态恢复。
/// @complexity F 个真面、E 条子边，遍历 O(F+E) 加回调，额外 O(F) 槽，无递归。
/// @thread_safety 两份暂存独占，无分配。失败可丢弃全部候选。
pub fn walk_material_dual(
    faces: &ArrangementFaces<'_, '_, '_, '_, '_>,
    nodes: &mut [MaterialDualNode], queue: &mut [usize], cancel: CancellationToken<'_>,
    mut visit: impl FnMut(usize, Option<(usize, bool)>) -> Result<()>,
) -> Result<()> {
    let n = faces.face_count();
    let nodes = nodes.get_mut(..n).ok_or_else(invalid)?;
    let queue = queue.get_mut(..n).ok_or_else(invalid)?;
    let root = faces.unbounded_face();
    for node in nodes.iter_mut() {
        observe(cancel)?;
        *node = MaterialDualNode::default();
    }
    let skeleton = faces.components();
    if root >= n { return Err(invalid()); }
    queue[0] = root;
    let (mut head, mut tail) = (0, 1);
    while head < tail {
        observe(cancel)?;
        let face = queue[head];
        head += 1;
        for cycle in faces.face_boundaries(face).ok_or_else(invalid)? {
            for half in skeleton.boundary_cycle(cycle).ok_or_else(invalid)? {
                observe(cancel)?;
                let [left, right] = faces.half_edge_faces(half).ok_or_else(invalid)?;
                if left != face { return Err(invalid()); }
                if right == root || nodes.get(right).ok_or_else(invalid)?.parent.is_some() { continue; }
                nodes[right] = MaterialDualNode { parent: Some((face, half)), first: None, next: nodes[face].first };
                nodes[face].first = Some(right);
                *queue.get_mut(tail).ok_or_else(invalid)? = right;
                tail += 1;
            }
        }
    }
    if tail != n { return Err(invalid()); }
    visit(root, None)?;
    let mut face = root;
    loop {
        observe(cancel)?;
        if let Some(child) = nodes[face].first.take() {
            let (parent, half) = nodes[child].parent.ok_or_else(invalid)?;
            if parent != face { return Err(invalid()); }
            nodes[face].first = nodes[child].next;
            visit(child, Some((half, true)))?;
            face = child;
        } else if let Some((parent, half)) = nodes[face].parent {
            visit(parent, Some((half, false)))?;
            face = parent;
        } else {
            return Ok(());
        }
    }
}
