use super::{CheckedArrangementRegion, verify_arrangement_boolean};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArrangementMaterial, MaterialBooleanOperation};

/// @brief 独立认证实际交候选。两份有序凭据和逐面真值沿用 [`verify_arrangement_boolean`]。
pub fn verify_arrangement_intersection<'s, 'm, 'o, 'a, 'n, 'd, 'v>(
    candidate: &'v ArrangementMaterial<'m, 'o, 's, 'a, 'n, 'd>,
    a: &CheckedArrangementRegion<'_, '_, '_, '_, '_, '_, '_>,
    b: &CheckedArrangementRegion<'_, '_, '_, '_, '_, '_, '_>,
    cancel: CancellationToken<'_>,
) -> Result<CheckedArrangementRegion<'s, 'm, 'o, 'a, 'n, 'd, 'v>> {
    verify_arrangement_boolean(candidate, a, b, MaterialBooleanOperation::Intersection, cancel)
}
