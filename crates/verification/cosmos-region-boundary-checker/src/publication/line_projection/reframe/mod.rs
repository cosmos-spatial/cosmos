//! 在同一直线上显式改变参数帧，保留原投影的真实点集。
mod change;
mod check;
mod entry;
pub use entry::reframe_projection;
#[cfg(test)]
mod tests;
