//! 三状态分别拥有同一已检查载荷；私有字段封闭数值资格迁移。
use cosmos_memory::{Frozen, SharedBuffer};
use cosmos_runtime::{BudgetedBuffer, PreparedResult};
use crate::IntegerSign;
mod check;
mod prepare;
mod finish;
mod read;
pub(super) use check::check_packed;

/// 已将同一Frozen与可信来源逐幅值精确比较；不保存来源借用。
/// 字段不可由sealed外拼接，失败仍完整恢复同一owner；无自定义Drop或分配。
pub(in crate::rational::owning) struct CheckedPacked<'l> {
    owner: BudgetedBuffer<'l, u32, Frozen>,
    sign: IntegerSign,
    numerator_used: usize,
    denominator_used: usize,
}
/// 同一已检查载荷与共享控制仍受ledger约束；只允许最后取消与唯一发布。
/// 失败返还完整Self，已受理取消后只作清理，不换token续跑；无隐式Clone。
pub struct PreparedRational<'l> {
    owner: PreparedResult<'l, u32>,
    sign: IntegerSign,
    numerator_used: usize,
    denominator_used: usize,
}
/// 与输入、创建ledger和token独立的规范有理数；载荷不可变，固定元数据私有。
/// 不提供任意pair、Default、Copy、隐式Clone或可写出口；真实SharedBuffer负责末释放。
pub struct Rational {
    owner: SharedBuffer<u32>,
    sign: IntegerSign,
    numerator_used: usize,
    denominator_used: usize,
}

#[cfg(test)]
mod contract;
