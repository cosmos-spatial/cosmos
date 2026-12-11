//! 同一次真实report的局部单槽观察；只在测试构建，不替代报告或业务分支。
mod kinds;
mod types;
mod before;
mod after;
mod lifecycle;
pub(super) mod cost;
#[cfg(test)]
mod contract;
pub(super) use kinds::{Phase,Count,Expected};
pub(super) use types::{Trace,TraceFaults,ReportCapture};
pub(super) use before::observe_before;
pub(super) use after::observe_after;
pub(super) use lifecycle::{reset,finish};
