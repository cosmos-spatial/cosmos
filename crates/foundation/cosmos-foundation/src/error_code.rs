/// 程序可判定的错误分类；数值用于诊断，不承诺跨版本 ABI 或序列化格式。
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum ErrorCode {
    /// 输入坐标超出声明范围。
    CoordinateOutOfRange = 1,
    /// 输入或调用的合同不匹配。
    ContractMismatch = 2,
    /// 输入规模超出声明上限。
    InputSizeExceeded = 3,
    /// 机器表示或存储尺寸容量不足。
    RepresentationCapacityExceeded = 4,
    /// 本次操作的资源预算不足。
    BudgetExceeded = 5,
    /// 实际分配失败。
    AllocationFailed = 6,
    /// 操作响应外部取消。
    Cancelled = 7,
    /// 候选未通过相应检查。
    CandidateRejected = 8,
    /// 库内不变量或调用上下文被违反。
    InternalInvariantViolation = 9,
    /// 查询的结果索引越界。
    ResultIndexOutOfRange = 10,
}
