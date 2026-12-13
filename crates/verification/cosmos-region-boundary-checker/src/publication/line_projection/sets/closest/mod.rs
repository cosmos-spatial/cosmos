//! 在同帧有序闭占用之间取最短连接段。
mod audit;
mod entry;
pub use entry::closest_projection_span;
mod rank;
mod scan;
#[cfg(test)]
mod tests;
