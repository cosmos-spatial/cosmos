//! 完整二维局部嵌入的水平极值细分、骨架分量和自身外部周期。

mod arc;
mod capacity;
mod partition;
mod result;
mod run;
mod storage;
mod subdivision;

pub use capacity::ArrangementComponentsCapacity;
pub use result::{ArrangementComponents, RefinedHalfEdgeView};
pub use storage::{
    ArrangementAnchorSlot, ArrangementComponent, ArrangementComponentsStorage, ArrangementSubedgeSlot,
};
