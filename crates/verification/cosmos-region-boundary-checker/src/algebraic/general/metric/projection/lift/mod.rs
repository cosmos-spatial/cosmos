//! 按原有理帧无损转写二次端点。
mod check;
pub(super) mod entry;
mod map;
pub(super) use map::endpoint;
#[cfg(test)]
mod tests;
