//! 线弧对点、片段及整圆的精确阈值分段。仅本模块可封存已核验的结果。

mod blocks;
mod circular_nearest;
mod constraints;
mod entry;
mod feasible;
mod map;
mod nearest;
mod partition;
mod result;
mod round_pairs;
pub(crate) use round_pairs::round_counts;
mod route;
mod screen;

pub use round_pairs::{RoundSupportContact, RoundSupportContacts, publish_round_support_contacts};
pub use round_pairs::{
    RoundSupportComponents, RoundSupportConnectivity, publish_round_support_components,
    publish_round_support_interior_components,
};
pub use round_pairs::{RoundSupportClearance, RoundSupportClearances, publish_round_support_clearances};
pub use route::{
    RouteClearanceProfile, RouteDomain, RouteKnot, RouteParameter, RoutePiece, RoutePosition,
    RouteFeasible, RouteInterval, RouteLocation,
    RouteNearest, RouteNearestInterval, RouteVisit,
    RouteFeasibleNearest, RouteOptimalInterval,
    RouteClearanceHit, RouteClearanceHits,
    RoutePadClearanceHits, RoutePadTarget,
    RouteRoundClearanceHits,
    RouteMarginProfile,
    publish_route_margin_profile,
    publish_route_clearance_hits,
    publish_route_pad_clearance_hits,
    publish_route_round_clearance_hits,
    publish_route_nearest_to,
    publish_route_clearance_profile,
};
mod sources;

pub use circular_nearest::{
    CircularNearestPositions, CircularNearestSources, CircularSource,
    publish_circular_nearest_among, publish_circular_nearest_positions,
};
pub use entry::publish_segment_clearance_profile;
pub use nearest::{
    SegmentNearestPositions, SegmentNearestSources, publish_segment_nearest_positions, publish_segment_nearest_among,
};
pub use feasible::{
    ArcFeasibleInterval, ArcFeasibleParameters, CircleFeasibleParameters, ClearanceCondition, ClearanceRule, ArcFeasibleNearest, CircleFeasibleNearest, FeasibleNearest, FeasibleSteps, FeasibleWindow, NearestSteps,
    SegmentInterval, SegmentParameters,
};
pub use map::{
    RouteStates,
    SegmentMap, SegmentEvent, CircleTraversal, CircleClearanceMap, publish_circle_obstacle_map,
    ClearanceFeet, ClearanceFoot, ClearanceFootKind, NearestSupports,
    RoundClearanceHits, RoundClearanceTarget,
    NearestRoundSupports, RoundSupport,
    ClearanceLocation, ClearancePoint, ClearanceStates, clearance_foot_grid_indices, clearance_grid_indices,
    ArcClearanceEvent, ArcClearanceMap, ClearanceChange, ClearanceCounts, ClearanceEvent, ClearanceMap, ClearanceMapCost, ClearanceTarget,
    ClearanceObstacle, ClearanceSupport,
    publish_arc_clearance_map, publish_arc_obstacle_map, publish_segment_obstacle_map, publish_segment_clearance_map,
};
pub(crate) use result::CheckedProfile;
pub use result::{ClearanceKnot, ClearanceParameter, ClearanceParameterParts, ClearanceProfile};
