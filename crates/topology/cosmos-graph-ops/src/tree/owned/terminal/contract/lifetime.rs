//! 固定三键公共独立寿命消费者；先取得读计划再创建，无Checker私有访问。
mod types;
mod plan;
mod host;
mod read;
mod cost;
pub(super) use types::LifetimeKind;
pub(super) use plan::plan;
pub(super) use host::run;
