//! 按窗口闭盒筛选完整材料或孔环，将有证的局部边界接入通用正则排列。

mod entry;
mod perforated;
mod projection;
mod selection;

pub(super) use entry::{admits, control_bytes, prepare};
pub(super) use projection::CheckedSources;
pub(super) use projection::{difference_control_bytes, with_difference_sources};

#[cfg(test)]
mod binding_tests;
