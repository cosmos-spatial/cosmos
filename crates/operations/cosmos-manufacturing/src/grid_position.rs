use core::cmp::Ordering;

/// 标量相对于显式可编码制造格号范围的位置。
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GridPosition {
    BelowRange,
    AboveRange,
    Exact(i64),
    /// 上下格号必相邻。`half` 比较查询值与两格正中间的位置。
    Between { lower: i64, upper: i64, half: Ordering },
}
