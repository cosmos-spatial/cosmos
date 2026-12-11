use super::{Execution, InputDomain};
use crate::error::capacity_error;
use cosmos_foundation::Result;
use cosmos_intersection::{ArrangementComponents, ArrangementFaceStorage, ArrangementFaces};
use cosmos_support_checker::CheckedEventEmbedding;

impl<'l> Execution<'l, '_> {
    /// @brief 由同批骨架生成完整面，逐档申领当前精化许可所需的精确槽。
    /// @post 前一档的借用及动态槽已全部释放才可开始下一档。仅隔离未决会升档。
    /// @complexity 许可最多倍增至已证上界 P，至多 O(log(P+2)) 次尝试，
    /// 连续尝试共享同一骨架及事件复核凭据。
    /// @thread_safety 全部暂存独占使用，沿调用的唯一账目计费。
    pub(super) fn probe_faces<T>(
        &self,
        skeleton: &ArrangementComponents<'_, '_, '_, '_>,
        embedding: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
        consume: impl FnOnce(
            &ArrangementFaces<'_, '_, '_, '_, '_>,
            &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
        ) -> Result<T>,
    ) -> Result<T> {
        let cancel = self.cancel;
        let (mut refinement, limit) = match self.domain {
            InputDomain::SegmentsOnly => {
                let limit = skeleton.segment_face_refinement_bits(cancel)?;
                (limit, limit)
            }
            InputDomain::LineArc => {
                let limit = skeleton.line_arc_face_refinement_bits(cancel)?;
                (16.min(limit), limit)
            }
        };
        loop {
            let plan = skeleton.arrangement_faces_capacity(refinement, cancel)?;
            let mut probes = self.slots(plan.probe_slots())?;
            let mut amplitudes = self.words(plan.amplitudes_layout().capacity())?;
            let mut cycle_faces = self.slots(plan.cycle_slots())?;
            let mut cycle_next = self.slots(plan.cycle_slots())?;
            let mut face_first = self.slots(plan.group_slots())?;
            let faces = skeleton.try_arrangement_faces(refinement, ArrangementFaceStorage {
                edges: self.slots(plan.edge_slots())?.as_mut_slice(),
                heights: self.slots(plan.height_slots())?.as_mut_slice(),
                projection_order: self.slots(plan.projection_order_slots())?.as_mut_slice(),
                projection_tree: self.slots(plan.projection_tree_slots())?.as_mut_slice(),
                workspace: self.words(plan.workspace_layout().capacity())?.as_mut_slice(),
                group_roots: self.slots(plan.group_slots())?.as_mut_slice(),
                probes: probes.as_mut_slice(), amplitudes: amplitudes.as_mut_slice(),
                cycle_faces: cycle_faces.as_mut_slice(), cycle_next: cycle_next.as_mut_slice(),
                face_first: face_first.as_mut_slice(),
            }, cancel)?;
            if let Some(faces) = faces {
                return consume(&faces, embedding);
            }
            if refinement == limit {
                return Err(capacity_error());
            }
            refinement = refinement.checked_mul(2).ok_or_else(capacity_error)?.min(limit);
        }
    }
}
