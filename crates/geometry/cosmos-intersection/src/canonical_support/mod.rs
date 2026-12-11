//! 完整同批事件到 DR-6 一维支撑及区间来源的派生。

mod capacity;
mod carrier;
mod coverage;
mod pieces;
mod result;
mod run;
mod storage;

pub use capacity::CanonicalSupportCapacity;
pub use carrier::CanonicalCarrier;
pub use coverage::SupportCoverageCutSlot;
pub use result::{CanonicalEdgeView, CanonicalSubinterval, CanonicalSubintervals, CanonicalSupport};
pub use storage::{CanonicalEdgeSlot, CanonicalPointSlot, CanonicalSupportStorage, SupportPieceSlot};
