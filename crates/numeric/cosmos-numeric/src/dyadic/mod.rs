//! 基于受控自然数运算的定格二进有向包围。

mod analytic;
mod arithmetic;
mod context;
mod integer;
mod interval;
mod storage;

pub use context::{DyadicContext, dyadic_control_bytes};
pub use interval::DyadicInterval;
