use super::ErrorFacts;

/// 自持有限分类；只描述提供者已有事实，不签发业务权限。
///
/// 不含资源、借用或外部文本，按值使用为 O(1)，不保留跨调用共享状态。
#[derive(Debug, Eq, PartialEq)]
pub enum Cleanup {
    Unavailable,
    NotStarted,
    InProgress,
    NoStorageAcquired,
    Completed,
    ErrorReturned(ErrorFacts),
}
