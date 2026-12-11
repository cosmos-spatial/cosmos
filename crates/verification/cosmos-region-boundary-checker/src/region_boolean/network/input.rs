use super::*;
use cosmos_intersection::{ArrangementFaces, ArrangementMaterialStorage, ContourClosure, ContourInput};
use cosmos_support_checker::{RegionOwnership, with_complete_contour_events, with_projected_fragments};
use core::{ptr, slice};

pub(super) fn control_bytes() -> u64 {
    size_of::<(
        [BudgetedScratch<'_, ContourInput<'_, '_, '_>>; 2], [BudgetedScratch<'_, usize>; 2],
        [ContourInput<'_, '_, '_>; 4], [ArrangementMaterialStorage<'_, '_>; 3],
        [RegionOwnership<'_>; 3], [CancellationToken<'_>; 5], [usize; 12], [u64; 8], [Result<()>; 5],
    )>() as u64
}

impl Execution<'_, '_> {
    /// 每条规范边是几何投影的一条开放来源。真面核验使用不含任何材料贡献的第二角色，
    /// 悬线、桥和闭轮廓都作为普通完整嵌入处理。
    pub(super) fn with_wire_faces<T>(
        &self, support: &PublishedSupport, consume: impl FnOnce(&ArrangementFaces<'_, '_, '_, '_, '_>) -> Result<T>,
    ) -> Result<T> {
        let cancel = self.cancel;
        with_projected_fragments(&[support], self.ledger, cancel, |fragments, bits| {
            let mut contours = BudgetedScratch::try_allocate(self.ledger, fragments.len())?;
            for fragment in fragments {
                observe(cancel)?;
                contours.push(ContourInput { fragments: slice::from_ref(fragment), closure: ContourClosure::Open })?;
            }
            let contours = contours.as_slice();
            with_complete_contour_events(contours, fragments.len(), bits, self.ledger, cancel, |complete| {
                require(ptr::eq(contours, complete.events().original_contours()))?;
                self.arrange(complete, contours, |faces, embedding| {
                    let plan = faces.material_capacity()?;
                    let owners = self.slots::<usize>(contours.len())?;
                    let mut deltas = self.slots(plan.atom_slots())?;
                    let mut members = self.slots(plan.face_slots())?;
                    let material = faces.material_for_input(owners.as_slice(), 2, 1, ArrangementMaterialStorage {
                        atom_deltas: deltas.as_mut_slice(), members: members.as_mut_slice(),
                        queue: self.slots(plan.face_slots())?.as_mut_slice(),
                    }, cancel)?;
                    let checked = self.check_input(&material, embedding,
                        RegionOwnership { contour_owners: owners.as_slice(), input_count: 2, input: 1 })?;
                    consume(checked.material().faces())
                })
            })
        })
    }
}
