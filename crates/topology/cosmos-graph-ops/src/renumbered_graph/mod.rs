//! 完整图的唯一构造→同Frozen独立检查→共享准备；不提前finish。
mod prepare;
mod construct;
mod endpoints;
mod payload;
mod scalars;
mod origins;
mod references;
mod append;
mod append_step;
mod inverse;
mod checked;
mod observed;
mod observed_input;
mod observed_cost;
mod terminal;
mod cost;
#[cfg(test)]
mod contract;
pub use prepare::prepare_directed_renumbered_graph_result;
pub use cost::directed_renumbered_graph_operation_control_cost;
pub use terminal::renumber_directed_graph;
