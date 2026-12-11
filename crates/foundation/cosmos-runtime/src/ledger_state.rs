/// 账目的调用内阶段；封闭后不能再次锁定费用。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LedgerState {
    /// 可登记新的 Pending 责任。
    Open,
    /// 全部可消费责任已结束，固定覆盖保持不变。
    Sealed,
    /// 两笔结果责任已移交；U/H保留历史，不得继续支取或再次封闭。
    ClosedWithResult,
}
