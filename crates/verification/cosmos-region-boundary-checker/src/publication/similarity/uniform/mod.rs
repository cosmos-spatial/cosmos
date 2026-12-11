//! 全弧发布区域的正有理纯缩放。

mod check;
mod entry;
mod fraction;
mod scale;
mod wide;
mod write;

pub(super) use entry::{control, prepare};
pub(super) use scale::Scale;
