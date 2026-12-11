//! 一批原始轮廓出现、候选对及已登记事件的精确归并。
mod capacity;
pub(crate) mod carrier;
pub(crate) mod compare;
mod contour_closure;
mod emit;
mod input;
mod occurrence;
mod order;
mod point;
mod point_geometry;
mod point_position;
mod result;
mod run;
pub(crate) mod sort;
mod source_direction;
mod storage;

pub use capacity::{EventMergeCapacity, event_merge_capacity};
pub(crate) use capacity::{bound_event_merge_capacity, support_point_bits};
pub use contour_closure::ContourClosure;
pub use input::{ContourInput, EventCandidatePair};
pub use point::EventPointSlot;
pub use point_position::PointPosition;
pub use result::{EdgeSources, EventEdgeView, EventMerge, EventSourceView, PointSources};
pub use run::merge_fragment_events;
pub(crate) use run::merge_qualified_fragment_events;
pub use source_direction::SourceDirection;
pub use storage::{
    EdgeCoverageSlot, EventCutSlot, EventEdge, EventMergeStorage, EventSource, PointCoverageSlot,
};
