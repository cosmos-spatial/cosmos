use super::{
    ArrangementMaterial, MaterialBooleanOperation,
    MaterialMember::{self, Inside, Outside}, selection::Selection,
};
use crate::overlap_preflight::observe;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

impl<'m, 'o, 's, 'a, 'n, 'd> ArrangementMaterial<'m, 'o, 's, 'a, 'n, 'd> {
    /// @brief 求同批两个材料输入的真面交候选，内部成员为 A ∧ B。
    /// 归属、成员槽、取消和执行成本沿用 [`Self::boolean`] 的合同。
    pub fn intersection(
        a: &'m Self,
        b: &'m Self,
        members: &'m mut [Option<MaterialMember>],
        cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        Self::boolean(a, b, MaterialBooleanOperation::Intersection, members, cancel)
    }

    /// @brief 逐真面构建两份材料的正则化并、交、有序差或对称差候选。
    /// @pre 两份材料为同一面批次上的输入 0、1，且直接借用同一份双输入轮廓归属。
    /// 成员槽已初始化、独占且不少于本批真面数。
    /// @post 候选绑定运算和两份实际材料；只选择二维开面，零面积接触不增加内部面。
    /// @note 精确真面及输入成员由该批排列给出。取消和失败均不产生候选，成员槽可重用。
    /// @complexity F 为真面数，时间 O(F)，借用 O(F) 输出槽，无申请。
    /// @thread_safety 只借两份不可变材料，成员槽由当前调用独占。
    pub fn boolean(
        a: &'m Self,
        b: &'m Self,
        operation: MaterialBooleanOperation,
        members: &'m mut [Option<MaterialMember>],
        cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        observe(cancel)?;
        if !core::ptr::eq(a.faces, b.faces)
            || !core::ptr::eq(a.contour_owners, b.contour_owners)
            || a.input_count != 2 || b.input_count != 2
            || a.input() != Some(0) || b.input() != Some(1)
        {
            return Err(Error::new(ErrorCode::ContractMismatch));
        }
        let members = members.get_mut(..a.faces.face_count())
            .ok_or_else(|| Error::new(ErrorCode::InternalInvariantViolation))?;
        let missing = || Error::new(ErrorCode::CandidateRejected);
        for (face, member) in members.iter_mut().enumerate() {
            observe(cancel)?;
            let left = a.member(face).ok_or_else(missing)? == Inside;
            let right = b.member(face).ok_or_else(missing)? == Inside;
            let inside = match operation {
                MaterialBooleanOperation::Intersection => left && right,
                MaterialBooleanOperation::Union => left || right,
                MaterialBooleanOperation::Difference => left && !right,
                MaterialBooleanOperation::SymmetricDifference => left != right,
            };
            *member = Some(if inside { Inside } else { Outside });
        }
        observe(cancel)?;
        Ok(Self {
            faces: a.faces,
            contour_owners: a.contour_owners,
            input_count: 2,
            selection: Selection::Boolean { operation, operands: [a, b] },
            members,
        })
    }
}
