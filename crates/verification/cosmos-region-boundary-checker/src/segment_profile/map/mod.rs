//! 按原位置合并已核验的单对分段，按组发布变动及三态计数。

mod check;
pub(super) mod codec;
mod collect;
mod coordinate;
pub(super) mod distance;
mod entry;
pub(super) mod feet;
mod feet_check;
mod foot;
mod location;
mod locate;
pub(super) mod nearest;
mod nearest_check;
mod path;
mod point;
pub(super) mod point_order;
mod point_source;
mod round_hits;
mod round_nearest;
mod round_table;
mod route_states;
mod states;
#[cfg(test)]
mod location_tests;
pub(super) use locate::{Coordinate, position_in};
pub(super) use path::{Path, workspace};
mod result;
mod table;
mod write;

pub use entry::{
    publish_arc_clearance_map, publish_arc_obstacle_map, publish_circle_obstacle_map,
    publish_segment_obstacle_map, publish_segment_clearance_map,
};
pub use nearest::NearestSupports;
pub use round_hits::{RoundClearanceHits, RoundClearanceTarget};
pub use round_nearest::{NearestRoundSupports, RoundSupport};
pub use route_states::RouteStates;
pub use feet::ClearanceFeet;
pub use foot::{ClearanceFoot, clearance_foot_grid_indices};
pub use cosmos_region_boundary::ClearanceFootKind;
pub use point::{ClearancePoint, clearance_grid_indices};
pub use location::{ClearanceLocation, ClearanceStates};
pub use result::{
    SegmentMap, SegmentEvent, CircleTraversal, CircleClearanceMap,
    ArcClearanceEvent, ArcClearanceMap, ClearanceChange, ClearanceCounts, ClearanceEvent, ClearanceMap, ClearanceMapCost, ClearanceTarget,
    ClearanceObstacle, ClearanceSupport,
};
