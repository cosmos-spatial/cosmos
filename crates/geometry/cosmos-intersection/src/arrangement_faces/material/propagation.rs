use super::{super::ArrangementFaces, MaterialMember, sources::relative_delta};
use crate::overlap_preflight::{invalid, observe};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

/// @brief 锚定无界面，沿完整对偶图传播并核对每条边的成员方程。
/// @pre 所有原子贡献均已形成；成员与队列各覆盖真实面的数量。
/// @post 每个面的成员已经赋值；各有向半边均满足 `m(左)−m(右)=δ`。
/// @complexity O(F+E) 时间，F 为面数、E 为细分子边数；每个面至多入队一次。
pub(super) fn propagate(
    faces: &ArrangementFaces<'_, '_, '_, '_, '_>,
    atom_deltas: &[i8],
    members: &mut [Option<MaterialMember>],
    queue: &mut [usize],
    cancel: CancellationToken<'_>,
) -> Result<()> {
    let components = faces.components();
    for member in members.iter_mut() {
        observe(cancel)?;
        *member = None;
    }
    let exterior = faces.unbounded_face();
    members[exterior] = Some(MaterialMember::Outside);
    queue[0] = exterior;
    let (mut head, mut tail) = (0, 1);
    while head < tail {
        observe(cancel)?;
        let face = queue[head];
        head += 1;
        let left = members[face].ok_or_else(invalid)? as i8;
        for cycle in faces.face_boundaries(face).ok_or_else(invalid)? {
            for half in components.boundary_cycle(cycle).ok_or_else(invalid)? {
                observe(cancel)?;
                let edge = components.half_edge(half).ok_or_else(invalid)?;
                let right = faces.cycle_face(edge.right_cycle).ok_or_else(invalid)?;
                let delta = relative_delta(atom_deltas[edge.atom], edge.direction);
                let expected = match left - delta {
                    0 => MaterialMember::Outside,
                    1 => MaterialMember::Inside,
                    _ => return Err(Error::new(ErrorCode::CandidateRejected)),
                };
                // 已赋值邻面仍须检查，覆盖所有非树边和左右同面的桥。
                if let Some(previous) = members[right] {
                    if previous != expected {
                        return Err(Error::new(ErrorCode::CandidateRejected));
                    }
                } else {
                    *queue.get_mut(tail).ok_or_else(invalid)? = right;
                    tail += 1;
                    members[right] = Some(expected);
                }
            }
        }
    }
    if tail != members.len() {
        return Err(invalid());
    }
    Ok(())
}
