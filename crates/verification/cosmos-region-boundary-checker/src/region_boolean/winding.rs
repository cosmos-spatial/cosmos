use super::{Execution, PreparedRegion};
use crate::error::cancel_at;
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_intersection::{ArrangementFaces, ArrangementMaterial, ArrangementWindingStorage, FillRule};
use cosmos_runtime::BudgetedScratch;
use cosmos_support_checker::{CheckedArrangementRegion, CheckedEventEmbedding, check_budgeted_arrangement_fill};
use core::mem::size_of;

impl<'l> Execution<'l, '_> {
    pub(super) fn prepare_fill(
        &self,
        faces: &ArrangementFaces<'_, '_, '_, '_, '_>,
        embedding: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
        rule: FillRule,
    ) -> Result<PreparedRegion<'l>> {
        let plan = faces.material_capacity()?;
        let mut windings = self.slots(plan.face_slots())?;
        let mut members = self.slots(plan.face_slots())?;
        // 求解暂存随本句归还。仅绕数和二值材料随实际候选进入独立核验及编号。
        let candidate = faces.material_for_fill(rule, ArrangementWindingStorage {
            windings: windings.as_mut_slice(), members: members.as_mut_slice(),
            atom_deltas: self.slots(plan.atom_slots())?.as_mut_slice(),
            queue: self.slots(plan.face_slots())?.as_mut_slice(),
        }, self.cancel)?;
        let checked = check_budgeted_arrangement_fill(&candidate, embedding, rule, self.ledger, self.cancel)
            .map_err(cancel_at(ErrorStage::CandidateValidation))?;
        self.number(&checked)
    }
}

pub(super) fn fixed_control_bytes() -> u64 {
    // 共用几何核验和编号的控制已计入 raw 几何上界，这里另记填充候选及其独占槽。
    size_of::<(
        [ArrangementWindingStorage<'_, '_>; 2], [BudgetedScratch<'_, i64>; 4],
        [Result<BudgetedScratch<'_, i64>>; 4],
        [ArrangementMaterial<'_, '_, '_, '_, '_, '_>; 2],
        Result<ArrangementMaterial<'_, '_, '_, '_, '_, '_>>,
        [CheckedArrangementRegion<'_, '_, '_, '_, '_, '_, '_>; 2],
        Result<CheckedArrangementRegion<'_, '_, '_, '_, '_, '_, '_>>,
        [FillRule; 4], [CancellationToken<'_>; 4], [&[Option<i64>]; 4],
        [usize; 12], [i64; 8], [u64; 4], [i128; 6], [Result<i128>; 2],
    )>() as u64
}
