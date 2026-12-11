/// 既有 Loan 四条写支持链的字节上界，不含 const 求值自身的辅助帧。
/// 只携带数值，不取得存储、资源准入或结构认证；05D 五字段含义保持。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct U64LoanWriteSupportCosts {
    pub capacity: u64,
    pub truncate: u64,
    pub fill_to: u64,
    pub as_mut_slice: u64,
}
