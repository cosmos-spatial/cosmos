use crate::LedgerState;

/// 按值只读观察的账目事实；修改本地副本不修改账目，也不签发权限。
///
/// 字节数均为精确 `u64`。字段依次对应 B/E/U/P/R/H/L，其中 U 包含 E；
/// P 与 U 仍包含被丢弃或遗忘而未显式消费的逻辑责任。复制为 O(1)，
/// ClosedWithResult中的U包含已移交结果，U-E为结果完整字节；没有退费。
/// 无分配、外部生命周期或共享可变状态；本值不承诺固定 ABI 布局。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LedgerSnapshot {
    pub state: LedgerState,
    pub borrowed: u64,
    pub exit: u64,
    pub used: u64,
    pub pending: u64,
    pub reserved: u64,
    pub high_water: u64,
    pub limit: u64,
}
