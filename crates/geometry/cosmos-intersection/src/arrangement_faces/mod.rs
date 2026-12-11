//! 同批排列的有理探测、周期归属与无界面。

mod bounds;
mod capacity;
mod geometry;
mod group;
mod height;
mod height_key;
mod isolation;
mod material;
mod probe_record;
mod projection;
mod rational_work;
mod ray;
mod result;
mod roots;
mod run;
mod storage;
mod window;

pub use capacity::ArrangementFaceCapacity;
pub use material::{
    ArrangementMaterial, ArrangementMaterialCapacity, ArrangementMaterialStorage, ArrangementWindingStorage,
    FillRule, MaterialBooleanOperation, MaterialDualNode, MaterialMember, MaterialProgram, MaterialStep, walk_material_dual,
};
pub use probe_record::FaceProbeSlot;
pub use result::{ArrangementFaces, FaceBoundaryCycles, FaceProbeEvidence, FaceProbeHit};
pub use storage::{ArrangementFaceStorage, ProbeEdgeSlot, ProbeHeightSlot};
