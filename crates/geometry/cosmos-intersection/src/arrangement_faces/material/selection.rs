use super::{ArrangementMaterial, FillRule, MaterialBooleanOperation, MaterialProgram};

/// 同批单输入来源贡献，或绑定运算和两份有序材料的真面候选。
pub(super) enum Selection<'m, 'o, 's, 'a, 'n, 'd> {
    Input { index: usize, atom_deltas: &'m [i8] },
    Winding { rule: FillRule, windings: &'m [Option<i64>] },
    Program { program: MaterialProgram<'m>, counts: &'m [Option<i64>] },
    Boolean {
        operation: MaterialBooleanOperation,
        operands: [&'m ArrangementMaterial<'m, 'o, 's, 'a, 'n, 'd>; 2],
    },
}
