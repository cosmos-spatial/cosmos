//! 完整源树单块复制，只生成未认证 Building。
mod build;
mod emit_loop;
mod emit_step;
mod word;
mod cost;
pub use build::build_owned_source_tree;
pub use cost::owned_source_tree_producer_control_cost;
#[cfg(test)]
mod contract;

pub use cost::owned_source_tree_query_planning_control_cost;
