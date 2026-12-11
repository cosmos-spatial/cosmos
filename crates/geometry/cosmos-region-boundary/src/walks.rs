use crate::storage::{UNSET, index, invariant_error, observe, slot};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArrangementMaterial, MaterialMember::{Inside, Outside}};

/// 按 §4.5 在每个连续内部扇区块配对，建立全部边界后继。
/// 次序取细分骨架的逆时针出边环。每个子边槽只服务唯一的边界方向。
pub(crate) fn pair_at_vertices(
    material: &ArrangementMaterial<'_, '_, '_, '_, '_, '_>,
    successors: &mut [u64],
    cancel: CancellationToken<'_>,
) -> Result<()> {
    for next in successors.iter_mut() {
        observe(cancel)?;
        *next = UNSET;
    }
    let skeleton = material.faces().components();
    for vertex in 0..skeleton.vertex_count() {
        observe(cancel)?;
        let ring = skeleton.outgoing(vertex).ok_or_else(invariant_error)?;
        let mut departure = None;
        let mut wrap_arrival = None;
        for branch in ring {
            observe(cancel)?;
            match material.half_edge_members(branch).ok_or_else(invariant_error)? {
                [Inside, Outside] => departure = Some(branch),
                [Outside, Inside] => {
                    let arrival = branch ^ 1;
                    if let Some(start) = departure.take() {
                        successors[arrival / 2] = slot(start)?;
                    } else {
                        wrap_arrival = Some(arrival);
                    }
                }
                _ => {}
            }
        }
        // 环首可能处于一个内部块中间。其先遇到的入端与最后的出端配对。
        match (wrap_arrival, departure) {
            (Some(arrival), Some(start)) => successors[arrival / 2] = slot(start)?,
            (None, None) => {}
            _ => return Err(invariant_error()),
        }
    }
    Ok(())
}

/// 后继是选中半边的有限置换。取走一个后继即标记该子边已被输出，
/// 并限制每条游走在回到起点前只消耗未访问的槽。
pub(crate) fn write_walks(
    material: &ArrangementMaterial<'_, '_, '_, '_, '_, '_>,
    successors: &mut [u64],
    edges: &mut [u64],
    starts: &mut [u64],
    cancel: CancellationToken<'_>,
) -> Result<usize> {
    let half_count = material.faces().components().half_edge_count();
    let mut written = 0;
    let mut walks = 0;
    for even in (0..half_count).step_by(2) {
        observe(cancel)?;
        if successors[even / 2] == UNSET {
            continue;
        }
        let first = match material.half_edge_members(even) {
            Some([Inside, Outside]) => even,
            Some([Outside, Inside]) => even ^ 1,
            _ => return Err(invariant_error()),
        };
        *starts.get_mut(walks).ok_or_else(invariant_error)? = slot(written)?;
        walks += 1;
        let mut half = first;
        loop {
            observe(cancel)?;
            let next = successors.get_mut(half / 2).ok_or_else(invariant_error)?;
            if *next == UNSET {
                return Err(invariant_error());
            }
            *edges.get_mut(written).ok_or_else(invariant_error)? = slot(half)?;
            written += 1;
            half = index(core::mem::replace(next, UNSET))?;
            if half == first {
                break;
            }
        }
    }
    if written != edges.len() {
        return Err(invariant_error());
    }
    Ok(walks)
}
