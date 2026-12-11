use super::{
    super::{ArrangementFaces, storage::prefix},
    ArrangementMaterial, MaterialBooleanOperation, MaterialMember, selection::Selection, winding,
};
use crate::overlap_preflight::{invalid, observe};
use cosmos_foundation::{CancellationToken, Result};

/// 稀疏区域程序中的一步。role 解释为本批唯一发布输入之一。
#[derive(Clone, Copy)]
pub struct MaterialStep {
    pub operation: MaterialBooleanOperation,
    pub role: usize,
}

/// 交换运算依逻辑出现重数选面。有序程序的第一步是并入种子。
#[derive(Clone, Copy)]
pub enum MaterialProgram<'a> {
    Count { operation: MaterialBooleanOperation, multiplicities: &'a [usize], occurrences: usize },
    Chain { steps: &'a [MaterialStep] },
}

impl<'o, 's, 'a, 'n, 'd> ArrangementFaces<'o, 's, 'a, 'n, 'd> {
    /// @brief 绑定本批真实面、轮廓角色及实际程序候选。签发由独立材料 Checker 完成。
    /// @pre 成员及覆盖数（如有）按本批面号排列，角色按原轮廓顺序排列。
    /// @post 借用给定的程序、实际成员与覆盖数。无申请、无发布。
    pub fn material_from_program<'m>(
        &'m self, contour_roles: &'m [usize], role_count: usize, program: MaterialProgram<'m>,
        members: &'m [Option<MaterialMember>], counts: &'m [Option<i64>],
        cancel: CancellationToken<'_>,
    ) -> Result<ArrangementMaterial<'m, 'o, 's, 'a, 'n, 'd>> {
        observe(cancel)?;
        Ok(ArrangementMaterial {
            faces: self,
            contour_owners: contour_roles,
            input_count: role_count,
            selection: Selection::Program { program, counts },
            members,
        })
    }

    /// @brief 从无界面的零沿全部子边求带符号覆盖数。非树边及桥也核对其方程。
    /// @pre deltas 按原子边号解释。成员及队列为独占初始化槽，调用方计量全部借用。
    /// @complexity F 个真面、E 条子边，时间 O(F+E)，额外 F 个队列槽。
    pub fn propagate_material_counts(
        &self, deltas: &[i64], counts: &mut [Option<i64>], queue: &mut [usize],
        cancel: CancellationToken<'_>,
    ) -> Result<()> {
        let atoms = self.components().rotation().events().edge_count();
        winding::propagate(self, deltas.get(..atoms).ok_or_else(invalid)?, prefix(counts, self.face_count())?,
            prefix(queue, self.face_count())?, cancel)
    }
}
