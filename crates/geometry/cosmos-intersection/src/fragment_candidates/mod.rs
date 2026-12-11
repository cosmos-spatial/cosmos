//! 闭包围盒覆盖、双轴扫描及与原批次绑定的候选。

mod arc_bounds;
mod bound_merge;
mod bound_source;
pub(crate) mod bounds;
mod capacity;
mod complete;
mod cross;
mod result;
mod run;
mod sweep;
pub use sweep::visit_ranked_closed_boxes;
pub(crate) mod tree;

pub use bounds::{FragmentBoundsSlot, FragmentBoundsSources};
pub use bound_merge::BoundEventMergePlan;
pub use capacity::{FragmentCandidateCapacity, fragment_candidate_capacity};
pub use complete::CompleteEventMerge;
pub use cross::{visit_cross_fragment_candidates, visit_cross_qualified_candidates, visit_ranked_cross_closed_boxes};
pub use result::FragmentCandidates;
pub use run::{
    FragmentCandidateWorkspace, PreparedFragmentCandidates, count_fragment_candidates, generate_fragment_candidates, prepare_fragment_candidates,
};
