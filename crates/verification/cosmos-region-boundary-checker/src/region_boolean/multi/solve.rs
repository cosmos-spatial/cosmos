use super::super::{Execution, PreparedRegion, invariant};
use crate::error::{capacity_error, observe, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{
    ArrangementFaces, ArrangementMaterial, MaterialBooleanOperation::{self, Difference, Intersection, SymmetricDifference, Union},
    MaterialDualNode, MaterialMember::{self, Inside, Outside}, MaterialProgram, MaterialStep, RefinedHalfEdgeView, SourceDirection,
    walk_material_dual,
};
use cosmos_runtime::BudgetedScratch;
use cosmos_support_checker::{CheckedEventEmbedding, check_budgeted_arrangement_program, material_program_check_control_bytes};
use core::mem::size_of;

mod chain;

pub(super) fn control_bytes() -> Result<u64> {
    let fixed = size_of::<(
        [ArrangementMaterial<'_, '_, '_, '_, '_, '_>; 3], [MaterialProgram<'_>; 4], [MaterialStep; 3],
        [BudgetedScratch<'_, Option<i64>>; 3], [BudgetedScratch<'_, Option<MaterialMember>>; 3],
        [BudgetedScratch<'_, usize>; 6], [BudgetedScratch<'_, MaterialDualNode>; 2],
        [BudgetedScratch<'_, u8>; 3], [BudgetedScratch<'_, bool>; 2], [BudgetedScratch<'_, i64>; 2],
        [Option<RefinedHalfEdgeView>; 2], [CancellationToken<'_>; 7], [usize; 26], [i64; 12], [Result<()>; 8],
    )>() as u64;
    fixed.checked_add(material_program_check_control_bytes()?).ok_or_else(capacity_error)
}

impl<'l> Execution<'l, '_> {
    /// 在已绑定共同排列中计算真正结果成员，独立 Checker 签发后只冻结最终边界。
    pub(super) fn prepare_program(
        &self, faces: &ArrangementFaces<'_, '_, '_, '_, '_>,
        checked: &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
        roles: &[usize], role_count: usize, program: MaterialProgram<'_>,
    ) -> Result<PreparedRegion<'l>> {
        let cancel = self.cancel;
        let mut members = self.slots::<Option<MaterialMember>>(faces.face_count())?;
        let mut counts = self.slots::<Option<i64>>(match program {
            MaterialProgram::Count { .. } => faces.face_count(),
            MaterialProgram::Chain { .. } => 0,
        })?;
        match program {
            MaterialProgram::Count { operation, multiplicities, occurrences } => {
                self.count_members(faces, roles, operation, multiplicities, occurrences, counts.as_mut_slice(), members.as_mut_slice())?;
            }
            MaterialProgram::Chain { steps } => {
                chain::solve(self, faces, roles, role_count, steps, members.as_mut_slice())?;
            }
        }
        let candidate = faces.material_from_program(roles, role_count, program, members.as_slice(), counts.as_slice(), cancel)?;
        let verified = check_budgeted_arrangement_program(&candidate, checked, roles, role_count, program, self.ledger, cancel)?;
        self.number(&verified)
    }

    /// 权重随真实有向边跨面传播。求和变宽到 i64 并逐次检查。
    fn count_members(
        &self, faces: &ArrangementFaces<'_, '_, '_, '_, '_>, roles: &[usize],
        operation: MaterialBooleanOperation, weights: &[usize], occurrences: usize,
        counts: &mut [Option<i64>], members: &mut [Option<MaterialMember>],
    ) -> Result<()> {
        let cancel = self.cancel;
        let events = faces.components().rotation().events();
        let mut deltas = BudgetedScratch::try_allocate(self.ledger, events.edge_count())?;
        for index in 0..events.edge_count() {
            observe(cancel)?;
            let mut total = 0i64;
            let mut claims = events.edge_sources(index).ok_or_else(invariant)?;
            while let Some((id, direction)) = claims.checked_next()? {
                observe(cancel)?;
                let contour = events.source(id).ok_or_else(invariant)?.contour();
                let role = *roles.get(contour).ok_or_else(invariant)?;
                let weight = i64::try_from(*weights.get(role).ok_or_else(invariant)?).map_err(|_| capacity_error())?;
                total = match direction {
                    SourceDirection::Forward => total.checked_add(weight),
                    SourceDirection::Reverse => total.checked_sub(weight),
                }.ok_or_else(capacity_error)?;
            }
            deltas.push(total)?;
        }
        faces.propagate_material_counts(deltas.as_slice(), counts, self.slots(faces.face_count())?.as_mut_slice(), cancel)?;
        let operand_count = i64::try_from(occurrences).map_err(|_| capacity_error())?;
        for (member, count) in members.iter_mut().zip(counts) {
            observe(cancel)?;
            let count = count.ok_or_else(invariant)?;
            require((0..=operand_count).contains(&count))?;
            let selected = match operation {
                Union => count > 0,
                Intersection => count == operand_count,
                SymmetricDifference => count % 2 != 0,
                Difference => return Err(invariant()),
            };
            *member = Some(if selected { Inside } else { Outside });
        }
        Ok(())
    }
}
