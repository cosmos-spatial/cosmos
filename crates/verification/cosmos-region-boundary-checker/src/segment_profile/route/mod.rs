//! 多片段原路径的接头身份、净距分段和目标组的最小裕量。

mod check;
mod codec;
mod collect;
mod entry;
mod hit_boxes;
mod hit_check;
mod hits;
mod hits_result;
mod intervals;
mod locate;
mod margin;
mod margin_check;
mod margin_events;
mod minimum;
mod nearest;
mod nearest_check;
mod optimal_ratio;
mod pad_hits;
mod round_hits;
mod optimum;
mod optimum_check;
mod optimum_cells;
mod optimum_view;
mod visit;
mod query;
mod ratio;
mod result;
mod rules;
mod rules_check;
mod types;
mod view;
#[cfg(test)]
mod nearest_tests;
#[cfg(test)]
mod optimum_tests;
#[cfg(test)]
mod query_tests;
#[cfg(test)]
mod rules_tests;
#[cfg(test)]
mod tests;

pub use entry::publish_route_clearance_profile;
pub use hits::publish_route_clearance_hits;
pub use hits_result::{RouteClearanceHit, RouteClearanceHits, RoutePadClearanceHits, RoutePadTarget, RouteRoundClearanceHits};
pub use round_hits::publish_route_round_clearance_hits;
pub use pad_hits::publish_route_pad_clearance_hits;
pub use margin::publish_route_margin_profile;
pub use minimum::{RouteNearest, RouteNearestInterval, RouteVisit};
pub use optimum_view::{RouteFeasibleNearest, RouteOptimalInterval};
pub use nearest::publish_route_nearest_to;
pub use view::{RouteFeasible, RouteInterval, RouteLocation};
pub use result::{RouteClearanceProfile, RouteKnot, RouteMarginProfile, RoutePosition};
pub use types::{RouteDomain, RouteParameter, RoutePiece};
pub(super) use hit_boxes::walk as walk_hits;
pub(super) use round_hits::{Scratch as RoundScratch, controls as round_controls};
