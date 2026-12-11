use super::{CheckedRegion, Execution};
use cosmos_foundation::Result;
use cosmos_intersection::{ArrangementFaces, ArrangementMaterial, ArrangementMaterialStorage};
use cosmos_support_checker::{
    CheckedEventEmbedding, RegionOwnership,
    check_budgeted_arrangement_input_pair, check_budgeted_arrangement_region,
};

impl<'l> Execution<'l, '_> {
    /// 在同一面批次核对共同几何和两份独立材料，按实际输入顺序借出已检材料。
    pub(super) fn with_checked_inputs<T>(
        &self,
        faces: &ArrangementFaces<'_, '_, '_, '_, '_>,
        embedding: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
        owners: &[usize],
        consume: impl FnOnce(&CheckedRegion<'_>, &CheckedRegion<'_>) -> Result<T>,
    ) -> Result<T> {
        let cancel = self.cancel;
        let plan = faces.material_capacity()?;
        let mut a_deltas = self.slots(plan.atom_slots())?;
        let mut b_deltas = self.slots(plan.atom_slots())?;
        let mut a_members = self.slots(plan.face_slots())?;
        let mut b_members = self.slots(plan.face_slots())?;
        let mut queue = self.slots(plan.face_slots())?;
        let a = faces.material_for_input(owners, 2, 0, ArrangementMaterialStorage {
            atom_deltas: a_deltas.as_mut_slice(), members: a_members.as_mut_slice(),
            queue: queue.as_mut_slice(),
        }, cancel)?;
        let b = faces.material_for_input(owners, 2, 1, ArrangementMaterialStorage {
            atom_deltas: b_deltas.as_mut_slice(), members: b_members.as_mut_slice(),
            queue: queue.as_mut_slice(),
        }, cancel)?;
        drop(queue);
        let [checked_a, checked_b] = check_budgeted_arrangement_input_pair([&a, &b], embedding, owners, self.ledger, cancel)?;
        consume(&checked_a, &checked_b)
    }

    pub(super) fn check_input<'s>(
        &self,
        candidate: &'s ArrangementMaterial<'s, 's, 's, 's, 's, 's>,
        embedding: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
        ownership: RegionOwnership<'_>,
    ) -> Result<CheckedRegion<'s>> {
        check_budgeted_arrangement_region(candidate, embedding, ownership, self.ledger, self.cancel)
    }
}
