mod definition;
mod construct;
mod identity;
mod access;
mod cost;
pub use definition::{EdgeU64PropertyView,PartialEdgeU64PropertyView};
pub use cost::edge_u64_property_control_cost;
#[cfg(test)]
mod contract;

pub(crate) use cost::query_frame;
