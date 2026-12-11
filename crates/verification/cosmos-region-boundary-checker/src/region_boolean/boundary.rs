use super::{CheckedRegion, Execution, PreparedRegion};
use crate::{error::cancel_at,publication::prepare_region, run::check_budgeted_numbering};
use cosmos_foundation::{ErrorStage,Result};
use cosmos_intersection::{ArrangementMaterial, MaterialBooleanOperation};
use cosmos_region_boundary::{
    RegionBoundaryComponentKeysStorage, RegionBoundaryNumberingStorage, RegionBoundaryPartitionStorage,
    RegionBoundaryStorage, RegionBoundaryWalkStartsStorage, build_region_boundary_component_keys,
    build_region_boundary_numbering, extract_region_boundary, partition_region_boundary,
    region_boundary_capacity, region_boundary_component_keys_capacity, region_boundary_numbering_capacity,
    region_boundary_partition_capacity, region_boundary_walk_starts_capacity,
    select_region_boundary_walk_starts,
};
use cosmos_support_checker::verify_arrangement_boolean;

impl<'l> Execution<'l, '_> {
    /// 从同批已检材料构造并复核请求的真面组合，再生成自持边界载荷。
    pub(super) fn prepare_boolean(
        &self,
        a: &CheckedRegion<'_>,
        b: &CheckedRegion<'_>,
        operation: MaterialBooleanOperation,
    ) -> Result<PreparedRegion<'l>> {
        self.prepare_boolean_with(a, b, operation, |_| {})
    }

    pub(super) fn prepare_boolean_with(
        &self, a: &CheckedRegion<'_>, b: &CheckedRegion<'_>, operation: MaterialBooleanOperation,
        before_freeze: impl FnOnce(&mut [u32]),
    ) -> Result<PreparedRegion<'l>> {
        let cancel = self.cancel;
        let mut members = self.slots(a.material().faces().face_count())?;
        let candidate = ArrangementMaterial::boolean(
            a.material(), b.material(), operation, members.as_mut_slice(), cancel,
        )?;
        let checked = verify_arrangement_boolean(&candidate, a, b, operation, cancel)?;
        self.number_with(&checked, before_freeze)
    }

    /// 同批不同成员面的有向边及规范编号在封存前完整独立核验。
    pub(super) fn number(&self, checked: &CheckedRegion<'_>) -> Result<PreparedRegion<'l>> {
        self.number_with(checked, |_| {})
    }

    fn number_with(
        &self, checked: &CheckedRegion<'_>, before_freeze: impl FnOnce(&mut [u32]),
    ) -> Result<PreparedRegion<'l>> {
        let cancel = self.cancel;
        let plan = region_boundary_capacity(checked, cancel)?;
        let mut boundary_slots = self.slots(plan.output_layout().capacity())?;
        let boundary = extract_region_boundary(checked, RegionBoundaryStorage {
            output: boundary_slots.as_mut_slice(),
            workspace: self.slots(plan.workspace_layout().capacity())?.as_mut_slice(),
        }, cancel)?;

        let plan = region_boundary_partition_capacity(&boundary, cancel)?;
        let mut partition_slots = self.slots(plan.output_layout().capacity())?;
        let partition = partition_region_boundary(&boundary, RegionBoundaryPartitionStorage {
            output: partition_slots.as_mut_slice(),
            indices: self.slots(plan.indices_layout().capacity())?.as_mut_slice(),
            workspace: self.words(plan.workspace_layout().capacity())?.as_mut_slice(),
        }, cancel)?;

        let plan = region_boundary_walk_starts_capacity(&partition, cancel)?;
        let mut start_slots = self.slots(plan.output_layout().capacity())?;
        let starts = select_region_boundary_walk_starts(&partition, RegionBoundaryWalkStartsStorage {
            output: start_slots.as_mut_slice(),
            workspace: self.words(plan.workspace_layout().capacity())?.as_mut_slice(),
        }, cancel)?;

        let plan = region_boundary_component_keys_capacity(&starts, cancel)?;
        let mut key_slots = self.slots(plan.output_layout().capacity())?;
        let keys = build_region_boundary_component_keys(&starts, RegionBoundaryComponentKeysStorage {
            output: key_slots.as_mut_slice(),
            workspace: self.words(plan.workspace_layout().capacity())?.as_mut_slice(),
        }, cancel)?;

        let plan = region_boundary_numbering_capacity(&keys, cancel)?;
        let mut numbering_slots = self.slots(plan.output_layout().capacity())?;
        let numbered = build_region_boundary_numbering(&keys, RegionBoundaryNumberingStorage {
            output: numbering_slots.as_mut_slice(),
            workspace: self.words(plan.workspace_layout().capacity())?.as_mut_slice(),
        }, cancel)?;

        let verified = check_budgeted_numbering(checked, &numbered, self.ledger, cancel)
            .map_err(cancel_at(ErrorStage::CandidateValidation))?;
        prepare_region(&verified, self.ledger, cancel, before_freeze)
    }
}
