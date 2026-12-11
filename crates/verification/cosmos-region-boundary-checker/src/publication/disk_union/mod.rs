//! 从原始异径圆盘构造同账的精确正则并集。

mod contours;
mod directory;
mod draft;
mod entry;
mod geometry;
mod matching;
mod number;
mod source;
mod sparse;
mod verify;
#[cfg(test)]
mod tests;

pub use entry::publish_disk_union;
