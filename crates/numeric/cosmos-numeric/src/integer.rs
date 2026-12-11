//! 严格符号与既有规范幅值的借用桥接；不拥有或改写数值存储。

use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use crate::{IntegerSign, NaturalRef, common::observe};

/// 私有符号与规范自然数幅值组成的精确整数，数学值为符号乘幅值。
/// Zero 与空幅值互为充要条件，负零和正符号配零均不能形成。
/// 只借原 limb backing；无默认、复制、任意字段构造或排序 trait。
/// backing 须存活到整数及其共享幅值借用最后使用，可共享只读别名。
pub struct IntegerRef<'a> {
    sign: IntegerSign,
    magnitude: NaturalRef<'a>,
}

impl<'a> IntegerRef<'a> {
    pub(crate) fn into_negated(self) -> Self {
        Self { sign: crate::rational_sum::negate(self.sign), magnitude: self.magnitude }
    }

    /// 按值读取数学符号；O(1) 时间/空间，无分配、取消观察或权限转移。
    pub fn sign(&self) -> IntegerSign { self.sign }

    /// 共享借出所持规范幅值，引用寿命受 self 限制，不复制或移出描述对象。
    /// O(1) 时间/空间，不改 backing、不分配；共享只读别名可并存。
    pub fn magnitude<'s>(&'s self) -> &'s NaturalRef<'a> { &self.magnitude }
}

/// 接管规范幅值描述对象，严格检查 Zero 当且仅当幅值为空。
///
/// 入口先观察取消；Cancelled 及观察错误原样传播。一致时成功形成精确整数，
/// 不一致返回空上下文 InternalInvariantViolation，不静默修复负零或重报外部输入。
/// NaturalRef 已保证幅值规范；成功结果只借其 limb backing，不借 token、
/// 原描述变量或工厂参数槽。失败消费描述对象但不写入/释放 backing，无部分结果。
/// 时间/额外空间 O(1)，无分配、unsafe 或尾观察；并发仅共享只读 backing。
pub fn integer_from_parts<'a, 'c>(sign: IntegerSign, magnitude: NaturalRef<'a>, cancel: CancellationToken<'c>) -> Result<IntegerRef<'a>> {
    let observed = observe(cancel);
    match observed { Ok(()) => (), Err(error) => return Err(error) }
    let magnitude_view = &magnitude;
    let limbs = NaturalRef::limbs(magnitude_view);
    let n = limbs.len();
    let empty = n == 0;
    let zero_sign = match sign { IntegerSign::Zero => true, IntegerSign::Negative | IntegerSign::Positive => false };
    let invalid = zero_sign != empty;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let assembled = IntegerRef { sign, magnitude };
    Ok(assembled)
}
