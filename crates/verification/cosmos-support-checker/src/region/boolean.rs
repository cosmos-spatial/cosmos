use super::CheckedArrangementRegion;
use crate::error::{observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArrangementMaterial, MaterialBooleanOperation, MaterialMember::{Inside, Outside}};
use core::ptr::eq;

/// @brief 按请求中的运算独立核对全部真面和实际有序材料来源。
/// @pre 两份输入凭据各自绑定同一真实面批次与同一权威归属的输入 0、1。
/// `operation` 来自本次调用请求。
/// @post 成功凭据绑定该候选、请求运算及其 A、B 来源链；检查覆盖无界外部及空结果。
/// @complexity F 为真面数，时间 O(F)，额外 O(1) 控制，无申请。
/// @thread_safety 全部输入只读，失败和取消均无凭据。
pub fn verify_arrangement_boolean<'s, 'm, 'o, 'a, 'n, 'd, 'v>(
    candidate: &'v ArrangementMaterial<'m, 'o, 's, 'a, 'n, 'd>,
    a: &CheckedArrangementRegion<'_, '_, '_, '_, '_, '_, '_>,
    b: &CheckedArrangementRegion<'_, '_, '_, '_, '_, '_, '_>,
    operation: MaterialBooleanOperation,
    cancel: CancellationToken<'_>,
) -> Result<CheckedArrangementRegion<'s, 'm, 'o, 'a, 'n, 'd, 'v>> {
    observe(cancel)?;
    let (actual_operation, [actual_a, actual_b]) = candidate.boolean_operands().ok_or_else(rejected)?;
    require(actual_operation == operation)?;
    let (a, b) = (a.material(), b.material());
    require(eq(actual_a, a) && eq(actual_b, b))?;
    require(a.input() == Some(0) && b.input() == Some(1)
        && a.input_count() == 2 && b.input_count() == 2 && candidate.input_count() == 2)?;
    require(eq(a.faces(), candidate.faces()) && eq(b.faces(), candidate.faces())
        && eq(a.contour_owners(), candidate.contour_owners())
        && eq(b.contour_owners(), candidate.contour_owners()))?;
    // 按 (A, B) 为 00、01、10、11 的次序列出规范 01 §4.12 的真值。
    let expected = match operation {
        MaterialBooleanOperation::Intersection => [Outside, Outside, Outside, Inside],
        MaterialBooleanOperation::Union => [Outside, Inside, Inside, Inside],
        MaterialBooleanOperation::Difference => [Outside, Outside, Inside, Outside],
        MaterialBooleanOperation::SymmetricDifference => [Outside, Inside, Inside, Outside],
    };
    for face in 0..candidate.faces().face_count() {
        observe(cancel)?;
        let left = a.member(face).ok_or_else(rejected)?;
        let right = b.member(face).ok_or_else(rejected)?;
        let index = 2 * usize::from(left == Inside) + usize::from(right == Inside);
        require(candidate.member(face) == Some(expected[index]))?;
    }
    observe(cancel)?;
    Ok(CheckedArrangementRegion { candidate })
}
