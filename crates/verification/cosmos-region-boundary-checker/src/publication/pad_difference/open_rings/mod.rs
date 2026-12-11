//! 以三枚真实圆盘直接建立四弧开口余料。
mod draft;
mod entry;
mod number;
mod qualification;
mod verify;
mod write;
#[cfg(test)]
mod tests;

pub(super) use entry::{control_bytes, prepare};
