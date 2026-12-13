//! 有向直段对闭线弧的净距事件。此处产生证据，公开分段由独立检查侧构造。

mod construct;
mod clearance_rule;
mod clearance_condition;
mod grouped;
mod feasible;
mod step_ranges;
mod evidence;
mod nearest;
mod route_nearest;
mod route_optimum;
mod route_rules;
mod objective;
mod exact;
mod factor;

pub use construct::build_events;
pub use clearance_rule::ClearanceRule;
pub use clearance_condition::ClearanceCondition;
pub use grouped::{build_grouped, grouped_controls};
pub use feasible::{build_feasible, first_step};
pub use step_ranges::merge_steps;
pub use evidence::{Candidate, Query, MAX_EVENTS};
pub use exact::{Exact, Parameter, Square};
pub(crate) use exact::{Leaf, row};
pub use factor::Factor;
pub use objective::{Projection, bracket};
pub use nearest::{Landmarks, landmarks, minimum_mask};
pub use route_nearest::nearest_route_runs;
pub use route_optimum::{RouteTrial, optimal_route_runs};
pub use route_rules::{qualified_route_runs, qualify};
