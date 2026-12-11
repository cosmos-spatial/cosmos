//! 严格分离的已发布材料的区域归并。

pub(crate) mod bounds;
pub(in crate::publication) mod compare;
pub(in crate::publication) mod directory;
mod entry;
mod seek;
mod verify;
mod write;
#[cfg(test)]
mod tests;

pub(crate) use entry::{control_bytes, prepare};
