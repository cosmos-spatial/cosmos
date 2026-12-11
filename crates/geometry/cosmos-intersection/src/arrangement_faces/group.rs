use super::{probe_record::FaceProbeSlot, result::END};
use crate::{
    ArrangementComponents,
    overlap_preflight::{invalid, observe},
};
use cosmos_foundation::{CancellationToken, Result};

/// @brief 对外部连接的森林作路径压缩，形成面索引和每面的边界周期链。
/// @pre 指向其他周期的每条连接来自自身外部周期，命中另一分量且最左 x 严格下降。
/// 自身外部周期至多一条出边。其余周期和全局外部标记均为根。
/// @post 根类完整分割全部周期，外部标记所在的面编号为 0。每条链不可变且不相交。
/// @complexity C+R 次索引操作，C 为分量数、R 为周期数。独占工作区 O(R)。
pub(super) fn assign(
    skeleton: &ArrangementComponents<'_, '_, '_, '_>,
    probes: &[FaceProbeSlot],
    faces: &mut [usize],
    next: &mut [usize],
    first: &mut [usize],
    roots: &mut [usize],
    cancel: CancellationToken<'_>,
) -> Result<usize> {
    let omega = faces.len();
    for (index, (root, head)) in roots.iter_mut().zip(first.iter_mut()).enumerate() {
        observe(cancel)?;
        *root = END;
        *head = END;
        if let Some(parent) = faces.get_mut(index) {
            *parent = index;
        }
    }
    roots[omega] = omega;
    for (component, probe) in skeleton.components().iter().zip(probes) {
        observe(cancel)?;
        let outside = component.exterior_cycle;
        let parent = faces.get_mut(outside).ok_or_else(invalid)?;
        if *parent != outside {
            return Err(invalid());
        }
        *parent = probe.target_cycle()?.unwrap_or(omega);
    }
    for start in 0..omega {
        observe(cancel)?;
        let mut node = start;
        let mut depth = 0;
        while roots[node] == END && faces[node] != node {
            observe(cancel)?;
            node = faces[node];
            depth += 1;
            if node > omega || depth > omega {
                return Err(invalid());
            }
        }
        let root = if roots[node] == END {
            node
        } else {
            roots[node]
        };
        let mut node = start;
        while roots[node] == END {
            observe(cancel)?;
            roots[node] = root;
            node = faces[node];
        }
    }
    let mut count = 1;
    for (cycle, &root) in roots[..omega].iter().enumerate() {
        observe(cancel)?;
        if root == cycle {
            first[root] = count;
            count += 1;
        }
    }
    for (face, &root) in faces.iter_mut().zip(roots.iter()) {
        observe(cancel)?;
        *face = if root == omega { 0 } else { first[root] };
    }
    for head in &mut first[..count] {
        observe(cancel)?;
        *head = END;
    }
    for (cycle, (&face, following)) in faces.iter().zip(next).enumerate().rev() {
        observe(cancel)?;
        *following = first[face];
        first[face] = cycle;
    }
    Ok(count)
}
