//! 按三符号域及同负反序精确比较借用整数。

use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken, Result};
use crate::{IntegerRef, IntegerSign, compare_natural, common::observe};

/// 精确比较受控整数，完整覆盖九种符号组合，同负幅值显式三向反序。
///
/// 输入须由严格工厂形成；两整数及 backing 只读，可共享别名，须活到调用结束。
/// 入口先观察取消；同号非零再调用一次真实自然数比较，包含其已有串行观察。
/// 所有错误原样传播，不伪造 Equal/零，确定结果后没有尾观察覆盖。
/// 异号/零分支 O(1)，同号非零最坏 O(n)，n 为等长幅值字数；额外空间 O(1)。
/// 无分配、输出 backing、unsafe 或寿命转移；数值完成不代替上层提交裁决。
pub fn compare_integer(left: &IntegerRef<'_>, right: &IntegerRef<'_>, cancel: CancellationToken<'_>) -> Result<Ordering> {
    let observed = observe(cancel);
    match observed { Ok(()) => (), Err(error) => return Err(error) }
    let left_sign = IntegerRef::sign(left);
    let right_sign = IntegerRef::sign(right);
    let signs = (left_sign, right_sign);
    let order = match signs {
        (IntegerSign::Negative, IntegerSign::Zero | IntegerSign::Positive) => Ordering::Less,
        (IntegerSign::Zero, IntegerSign::Negative) => Ordering::Greater,
        (IntegerSign::Zero, IntegerSign::Zero) => Ordering::Equal,
        (IntegerSign::Zero, IntegerSign::Positive) => Ordering::Less,
        (IntegerSign::Positive, IntegerSign::Negative | IntegerSign::Zero) => Ordering::Greater,
        (IntegerSign::Positive, IntegerSign::Positive) | (IntegerSign::Negative, IntegerSign::Negative) => {
            let left_magnitude = IntegerRef::magnitude(left);
            let right_magnitude = IntegerRef::magnitude(right);
            let compared = compare_natural(left_magnitude, right_magnitude, cancel);
            match compared {
                Err(error) => return Err(error),
                Ok(magnitude_order) => {
                    let negative = match left_sign { IntegerSign::Negative => true, IntegerSign::Zero | IntegerSign::Positive => false };
                    if negative {
                        match magnitude_order { Ordering::Less => Ordering::Greater, Ordering::Equal => Ordering::Equal, Ordering::Greater => Ordering::Less }
                    } else { magnitude_order }
                }
            }
        }
    };
    Ok(order)
}
