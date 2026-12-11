pub(super) mod arithmetic;mod frames;mod support;mod query;
mod observed_delta;
pub use query::directed_renumbered_graph_operation_control_cost;

#[cfg(test)]
mod contract;

mod preflight;
pub(in crate::renumbered_graph) use preflight::preflight_control_cost;

/// 仅测试逐父对照的数值投影；不开放私有事实类型或业务签发权限。
#[cfg(test)]
pub(in crate::renumbered_graph) const fn parent_values()->[Option<u64>;20]{[
 frames::query(),frames::prepare(),frames::construct(),frames::endpoints(),frames::payload(),frames::scalars(),frames::origins(),frames::references(),frames::append64(),frames::append8(),frames::copy64(),frames::copy8(),frames::leaves(),frames::drops(),frames::inverse_v(),frames::inverse_step_v(),frames::inverse_e(),frames::inverse_step_e(),observed_delta::wrapper(),super::observed_cost::all()
]}
