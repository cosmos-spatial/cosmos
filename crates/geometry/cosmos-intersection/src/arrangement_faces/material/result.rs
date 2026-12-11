use super::{super::ArrangementFaces, FillRule, MaterialBooleanOperation, MaterialMember, MaterialProgram, selection::Selection, sources::relative_delta};

/// 同批真实面上选中的二值材料及其来源见证。
/// 面和半边编号属于所借面批次，原子边编号属于该批原事件。
pub struct ArrangementMaterial<'m, 'o, 's, 'a, 'n, 'd> {
    pub(super) faces: &'m ArrangementFaces<'o, 's, 'a, 'n, 'd>,
    pub(super) contour_owners: &'m [usize],
    pub(super) input_count: usize,
    pub(super) selection: Selection<'m, 'o, 's, 'a, 'n, 'd>,
    pub(super) members: &'m [Option<MaterialMember>],
}

impl<'m, 'o, 's, 'a, 'n, 'd> ArrangementMaterial<'m, 'o, 's, 'a, 'n, 'd> {
    pub fn faces(&self) -> &'m ArrangementFaces<'o, 's, 'a, 'n, 'd> {
        self.faces
    }

    pub fn contour_owners(&self) -> &'m [usize] {
        self.contour_owners
    }

    pub fn input_count(&self) -> usize {
        self.input_count
    }

    /// 单输入材料的输入编号。组合运算使用独立的来源证据。
    pub fn input(&self) -> Option<usize> {
        match self.selection {
            Selection::Input { index, .. } => Some(index),
            _ => None,
        }
    }

    /// 仅对交候选返回实际借用的有序来源。
    pub fn intersection_operands(&self) -> Option<[&'m Self; 2]> {
        match self.boolean_operands() {
            Some((MaterialBooleanOperation::Intersection, operands)) => Some(operands),
            _ => None,
        }
    }

    /// 组合材料的实际运算标签及有序来源。
    pub fn boolean_operands(&self) -> Option<(MaterialBooleanOperation, [&'m Self; 2])> {
        match self.selection {
            Selection::Boolean { operation, operands } => Some((operation, operands)),
            _ => None,
        }
    }

    /// 填充候选的实际规则和逐面绕数，供独立 Checker 验证。
    pub fn fill_witness(&self) -> Option<(FillRule, &'m [Option<i64>])> {
        match self.selection {
            Selection::Winding { rule, windings } => Some((rule, windings)),
            _ => None,
        }
    }

    /// 实际区域程序及其覆盖数证据。只有批量计数规则包含覆盖数。
    pub fn program_witness(&self) -> Option<(MaterialProgram<'m>, &'m [Option<i64>])> {
        match self.selection {
            Selection::Program { program, counts } => Some((program, counts)),
            _ => None,
        }
    }

    /// 查询面是否属于材料内部。O(1)，越界返回 `None`。
    pub fn member(&self, face: usize) -> Option<MaterialMember> {
        self.members.get(face).copied().flatten()
    }

    /// 读取半边左、右面的材料成员。O(1)，越界返回 `None`。
    pub fn half_edge_members(&self, half: usize) -> Option<[MaterialMember; 2]> {
        let [left, right] = self.faces.half_edge_faces(half)?;
        Some([self.member(left)?, self.member(right)?])
    }

    /// 读取相对原子边参考正向的贡献。0、+1、−1 分别对应无覆盖、同向、反向。
    /// O(1)，越界、填充候选或组合材料返回 `None`。
    pub fn atom_delta(&self, atom: usize) -> Option<i8> {
        match self.selection {
            Selection::Input { atom_deltas, .. } => atom_deltas.get(atom).copied(),
            _ => None,
        }
    }

    /// 读取沿半边方向的贡献。沿同一原子边正向细分的各子边取得同一贡献。
    /// O(1)，越界返回 `None`。
    pub fn half_edge_delta(&self, half: usize) -> Option<i8> {
        let edge = self.faces.components().half_edge(half)?;
        Some(relative_delta(self.atom_delta(edge.atom)?, edge.direction))
    }
}
