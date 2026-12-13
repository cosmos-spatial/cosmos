//! 对已发布的同一条路径施加逐目标下限或目标组条件，交付全部可行分量。

mod check;
mod circular_objective;
mod circular_limit;
pub(super) mod circular_order;
mod entry;
mod group_check;
mod group_entry;
mod domain;
mod minimum;
mod membership;
mod nearest_to;
mod objective;
mod objective_check;
pub(super) mod ratio;
mod ratio_check;
mod result;
mod steps;
mod step_check;
mod step_entry;
mod step_result;
mod step_minimum;
mod step_objective;
mod window;
mod window_check;
mod window_view;

pub use minimum::{ArcFeasibleNearest, CircleFeasibleNearest, FeasibleNearest};
pub use step_minimum::NearestSteps;
pub use step_result::FeasibleSteps;
pub use window_view::FeasibleWindow;

pub use result::{
    ArcFeasibleInterval, ArcFeasibleParameters, CircleFeasibleParameters, FeasibleInterval,
    FeasibleParameters, SegmentParameters, SegmentInterval,
};
pub use cosmos_region_boundary::segment_profile::{ClearanceCondition, ClearanceRule};
