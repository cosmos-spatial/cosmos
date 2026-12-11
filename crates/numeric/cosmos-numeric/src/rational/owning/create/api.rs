//! 两个普通业务包装，只向同一 P03 转交原始值与可选取消状态。
use cosmos_foundation::{CancellationState, Result};
use crate::Rational;
use super::run::create_rational_from_i128_impl;

/// 精确创建完整 i128 域的整数比，成功分母为正、互素且零唯一为 0/1。
/// 分母零返回 ContractMismatch/InputValidation；MIN/-1 可得到正 2^127。
/// 结果独立拥有，不借输入、调用内数组或账目；无浮点、吸附或有符号除法。
/// K<=128 为最大输入位数，保守时间 O(K³)、动态存储 O(K) 位；完整控制
/// 由静态 E0 和实际 E 覆盖。失败清理后至多报告一次，报告失败不改业务错。
/// 无共享可写数值状态；分配与报告使用具名后端，平台及机器栈边界另计。
pub fn create_rational_from_i128(numerator: i128, denominator: i128) -> Result<Rational> {
    let cancellation = None;
    let received = create_rational_from_i128_impl(numerator, denominator, cancellation);
    received
}

/// 同一精确创建合同，先观察同一 cancellation，再检查原始零分母。
/// 最后取消与发布沿 08N 唯一 finish；已受理取消清理后静默，清理故障优先。
/// 不保留 state 借用；其他线程可请求取消，成功发布后的迟到取消不撤销结果。
/// K<=128，保守 O(K³) 时间/O(K) 位动态存储，固定控制及错误合同同普通入口。
pub fn create_rational_from_i128_with_cancellation(
    numerator: i128, denominator: i128, cancellation: &CancellationState,
) -> Result<Rational> {
    let cancellation = Some(cancellation);
    let received = create_rational_from_i128_impl(numerator, denominator, cancellation);
    received
}
