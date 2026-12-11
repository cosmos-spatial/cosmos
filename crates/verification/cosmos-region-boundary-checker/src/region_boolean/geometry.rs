use super::Execution;
use crate::error::cancel_at;
use cosmos_foundation::{ErrorStage,Result};
use cosmos_intersection::{
    ArrangementComponentsStorage, ArrangementFaces, ArrangementRotationStorage, CompleteEventMerge,
    ContourInput,
};
use cosmos_support_checker::{CheckedEventEmbedding, check_complete_event_embedding};

impl<'l> Execution<'l, '_> {
    /// @brief 核对本批完整事件后构造真实面，在同步消费函数中同时借出面和事件凭据。
    /// @pre `contours` 是用于构造 `complete` 的原轮廓。发布区域的重借再与各自来源核对。
    /// @post 消费结束后独占的环序、骨架及面暂存全部归还。
    pub(super) fn arrange<T>(
        &self,
        complete: &CompleteEventMerge<'_, '_, '_, '_, '_>,
        contours: &[ContourInput<'_, '_, '_>],
        consume: impl FnOnce(
            &ArrangementFaces<'_, '_, '_, '_, '_>,
            &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
        ) -> Result<T>,
    ) -> Result<T> {
        let cancel = self.cancel;
        let embedding = check_complete_event_embedding(complete, contours, self.ledger, cancel)
            .map_err(cancel_at(ErrorStage::CandidateValidation))?;

        let plan = complete.plan_arrangement_rotation(cancel)?;
        let capacity = plan.capacity();
        let mut offsets = self.slots(capacity.vertex_offset_slots())?;
        let mut outgoing = self.slots(capacity.half_edge_slots())?;
        let mut next = self.slots(capacity.half_edge_slots())?;
        let rotation_words = capacity.workspace_layout().capacity();
        let rotation = plan.run(ArrangementRotationStorage {
            vertex_offsets: offsets.as_mut_slice(), outgoing: outgoing.as_mut_slice(),
            left_next: next.as_mut_slice(),
            workspace: self.words(rotation_words)?.as_mut_slice(),
        }, cancel)?;

        let plan = rotation.arrangement_components_capacity()?;
        let (h, v) = (plan.half_edge_slots(), plan.vertex_slots());
        let mut amplitudes = self.words(plan.anchor_amplitudes_layout().capacity())?;
        let mut anchors = self.slots(plan.anchor_slots())?;
        let mut edges = self.slots(plan.edge_slots())?;
        let mut atom_offsets = self.slots(plan.atom_offset_slots())?;
        let mut left_next = self.slots(h)?;
        let mut right_next = self.slots(h)?;
        let mut left_cycles = self.slots(h)?;
        let mut cycle_starts = self.slots(h)?;
        let mut vertex_components = self.slots(v)?;
        let mut components = self.slots(v)?;
        let skeleton = rotation.arrangement_components(ArrangementComponentsStorage {
            anchors: anchors.as_mut_slice(), anchor_amplitudes: amplitudes.as_mut_slice(),
            edges: edges.as_mut_slice(), atom_offsets: atom_offsets.as_mut_slice(),
            left_next: left_next.as_mut_slice(), right_next: right_next.as_mut_slice(),
            left_cycles: left_cycles.as_mut_slice(), cycle_starts: cycle_starts.as_mut_slice(),
            vertex_components: vertex_components.as_mut_slice(), components: components.as_mut_slice(),
            queue: self.slots(v)?.as_mut_slice(),
            workspace: self.words(plan.workspace_layout().capacity())?.as_mut_slice(),
        }, cancel)?;

        self.probe_faces(&skeleton, &embedding, consume)
    }
}
