//! Producer 具名新父帧、受检组合和查询登记。

mod arithmetic;
mod frames;
mod paths;
mod support;
mod query;
#[cfg(test)]
mod contract;

pub use query::directed_topology_producer_control_cost;

mod preflight;
pub(crate) use preflight::directed_query_planning_control_cost;

pub use preflight::directed_renumbered_graph_query_planning_control_cost;
