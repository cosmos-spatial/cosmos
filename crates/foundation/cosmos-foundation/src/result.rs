use crate::Error;

/// 原生成功值或结构化错误；成功值 `T` 的资源和生命周期成本由其自身合同决定。
pub type Result<T> = core::result::Result<T, Error>;
