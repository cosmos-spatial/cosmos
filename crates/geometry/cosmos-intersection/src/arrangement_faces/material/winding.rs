use super::{
    super::{ArrangementFaces, capacity::overflow, storage::prefix},
    ArrangementMaterial, ArrangementWindingStorage, FillRule,
    MaterialMember::{Inside, Outside}, selection::Selection,
};
use crate::{ContourClosure, EventMerge, SourceDirection, overlap_preflight::{invalid, observe}};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

impl<'o, 's, 'a, 'n, 'd> ArrangementFaces<'o, 's, 'a, 'n, 'd> {
    /// @brief 在本批完整细分上累加闭轮廓的有向重数并计算选面候选。
    /// @pre 原轮廓均声明闭合，片段已依该声明精确连接。存储由调用方独占、初始化并计量。
    /// @post 外面绕数为 0，每条细分边满足 w(左) − w(右) 等于沿该边方向的来源净重数。
    /// 成功视图借用实际绕数与二值成员；贡献及队列可立即归还。
    /// @complexity O(C+A+J+E+F) 时间，O(A+F) 槽。C、A、J、E、F 分别为轮廓数、
    /// 原子边数、逐原子边来源出现总数、细分边数与面数。
    /// @thread_safety 无共享写状态，无申请；失败时调用方可重新独占借用全部槽。
    pub fn material_for_fill<'m>(
        &'m self,
        rule: FillRule,
        storage: ArrangementWindingStorage<'m, '_>,
        cancel: CancellationToken<'_>,
    ) -> Result<ArrangementMaterial<'m, 'o, 's, 'a, 'n, 'd>> {
        observe(cancel)?;
        let events = self.components().rotation().events();
        for contour in events.original_contours() {
            observe(cancel)?;
            if contour.closure != ContourClosure::Closed {
                return Err(Error::new(ErrorCode::ContractMismatch));
            }
        }
        let deltas = prefix(storage.atom_deltas, events.edge_count())?;
        let windings = prefix(storage.windings, self.face_count())?;
        let members = prefix(storage.members, self.face_count())?;
        let queue = prefix(storage.queue, self.face_count())?;
        collect(events, deltas, cancel)?;
        propagate(self, deltas, windings, queue, cancel)?;
        for (member, winding) in members.iter_mut().zip(windings.iter()) {
            observe(cancel)?;
            let winding = winding.ok_or_else(invalid)?;
            let inside = match rule {
                FillRule::EvenOdd => winding % 2 != 0,
                FillRule::NonZero => winding != 0,
            };
            *member = Some(if inside { Inside } else { Outside });
        }
        observe(cancel)?;
        Ok(ArrangementMaterial {
            faces: self,
            contour_owners: &[],
            input_count: 0,
            selection: Selection::Winding { rule, windings },
            members,
        })
    }
}

fn collect(
    events: &EventMerge<'_, '_, '_, '_, '_>,
    deltas: &mut [i64],
    cancel: CancellationToken<'_>,
) -> Result<()> {
    for (atom, delta) in deltas.iter_mut().enumerate() {
        observe(cancel)?;
        *delta = 0;
        for (_, direction) in events.edge_sources(atom).ok_or_else(invalid)? {
            observe(cancel)?;
            let increment = match direction {
                SourceDirection::Forward => 1,
                SourceDirection::Reverse => -1,
            };
            *delta = delta.checked_add(increment).ok_or_else(overflow)?;
        }
    }
    Ok(())
}

pub(super) fn propagate(
    faces: &ArrangementFaces<'_, '_, '_, '_, '_>,
    deltas: &[i64],
    windings: &mut [Option<i64>],
    queue: &mut [usize],
    cancel: CancellationToken<'_>,
) -> Result<()> {
    for winding in windings.iter_mut() {
        observe(cancel)?;
        *winding = None;
    }
    let exterior = faces.unbounded_face();
    windings[exterior] = Some(0);
    queue[0] = exterior;
    let (mut head, mut tail) = (0, 1);
    let skeleton = faces.components();
    while head < tail {
        observe(cancel)?;
        let face = queue[head];
        head += 1;
        let left = windings[face].ok_or_else(invalid)?;
        for cycle in faces.face_boundaries(face).ok_or_else(invalid)? {
            for half in skeleton.boundary_cycle(cycle).ok_or_else(invalid)? {
                observe(cancel)?;
                let edge = skeleton.half_edge(half).ok_or_else(invalid)?;
                let right = faces.cycle_face(edge.right_cycle).ok_or_else(invalid)?;
                let delta = deltas[edge.atom];
                let expected = match edge.direction {
                    SourceDirection::Forward => left.checked_sub(delta),
                    SourceDirection::Reverse => left.checked_add(delta),
                }.ok_or_else(overflow)?;
                // 非树边和两侧同面的桥同样满足面差方程。
                if let Some(previous) = windings[right] {
                    if previous != expected {
                        return Err(Error::new(ErrorCode::CandidateRejected));
                    }
                } else {
                    *queue.get_mut(tail).ok_or_else(invalid)? = right;
                    tail += 1;
                    windings[right] = Some(expected);
                }
            }
        }
    }
    if tail != windings.len() {
        return Err(invalid());
    }
    Ok(())
}
