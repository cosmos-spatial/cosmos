//! 两个同帧投影的闭集合最小间距与整纳米阈值比较。
mod check;
mod entry;
pub use entry::compare_projection_gap;
mod scan;
mod sign;

#[cfg(test)]
mod tests;
