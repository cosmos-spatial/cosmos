//! 固定原始域上的顶点/边完整有序来源行，不认证外部业务声明。
mod definition;
mod construct;
mod access;
mod binding;
mod cost;
#[cfg(test)] mod contract;
pub use definition::{VertexOriginsView,EdgeOriginsView};
pub use cost::directed_origins_schema_control_cost;

pub(crate) use cost::query_frame;
