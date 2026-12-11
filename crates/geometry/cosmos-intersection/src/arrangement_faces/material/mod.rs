//! 同批原轮廓归属、原子开边贡献与逐输入材料面成员。

mod boolean;
mod dual;
mod fill_rule;
mod member;
mod operation;
mod propagation;
mod program;
mod result;
mod run;
mod selection;
mod sources;
mod storage;
mod winding;

pub use member::MaterialMember;
pub use fill_rule::FillRule;
pub use dual::{MaterialDualNode, walk_material_dual};
pub use program::{MaterialProgram, MaterialStep};
pub use operation::MaterialBooleanOperation;
pub use result::ArrangementMaterial;
pub use storage::{ArrangementMaterialCapacity, ArrangementMaterialStorage, ArrangementWindingStorage};
