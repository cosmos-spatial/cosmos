//! 按符号分支精确裁决单根式，不无条件平方。
use core::cmp::Ordering;
use crate::{IntegerSign, RationalRef, QuadraticComparisonCapacity, QuadraticWorkspace,
    RationalSlot, RationalWorkspace, RationalOperationCapacity, mul_rational, sub_rational,
    common::observe, quadratic_workspace::{check_input, check_storage, reborrow}};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

/// 精确返回 sign(p+epsilon√r)，用 Ordering 相对零表示；r≥0，允许平方及零。
/// 输入规范且只读，epsilon 可为三种符号；负 r 为 InternalInvariantViolation。
/// capacity 的 L 覆盖 p/r；九有理槽及八工作槽均须完整初始化、互斥且不交输入。
/// 先取消、再完整预检，所有错误原传且不交付符号；写前拒绝时所有片保持。
/// 成功结果不借工作区，失败后结束本次路径可重新使用；输入始终不变。
/// 同号不平方，异号比较 p²−r；算术次数 O(1)，最坏时间 O(L³)、空间 O(L) 位。
/// 无分配、unsafe 或共享写；工作区独占，取消沿原语有界段传播。
pub fn sign_single_radical(
    p: &RationalRef<'_, '_>, epsilon: IntegerSign, r: &RationalRef<'_, '_>,
    workspace: QuadraticWorkspace<'_>, capacity: &QuadraticComparisonCapacity,
    cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    observe(cancel)?;
    check_input(p, capacity)?;
    check_input(r, capacity)?;
    check_storage(&workspace, capacity)?;
    if matches!(r.numerator().sign(), IntegerSign::Negative) {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let QuadraticWorkspace { comparisons: [_, _, _, _, _, _, _, mut square, mut difference], mut arithmetic } = workspace;
    single_radical_sign(p, epsilon, Some(r), &mut square, &mut difference, &mut arithmetic, &capacity.operation, cancel)
}

/// 已预检复合算法内部的同一符号核；r=None 是临时有理退化，不创造持久身份。
/// C7/C8 与 p/r 分离；实际四则逐步核 M/W 许可，输入可以超过初始 L 而仍受 M 界约束。
pub(crate) fn single_radical_sign(
    p: &RationalRef<'_, '_>, epsilon: IntegerSign, r: Option<&RationalRef<'_, '_>>,
    square: &mut RationalSlot<'_>, difference: &mut RationalSlot<'_>,
    arithmetic: &mut RationalWorkspace<'_>, capacity: &RationalOperationCapacity,
    cancel: CancellationToken<'_>,
) -> Result<Ordering> {
    let ps = sign_order(p.numerator().sign());
    let es = sign_order(epsilon);
    let Some(r) = r else { return Ok(ps); };
    if es == Ordering::Equal || matches!(r.numerator().sign(), IntegerSign::Zero) { return Ok(ps); }
    if ps == Ordering::Equal { return Ok(es); }
    if ps == es { return Ok(ps); }
    let squared = mul_rational(p, p, &mut *square.numerator, &mut *square.denominator,
        reborrow(arithmetic), capacity, cancel)?;
    let difference = sub_rational(&squared, r, &mut *difference.numerator, &mut *difference.denominator,
        reborrow(arithmetic), capacity, cancel)?;
    let order = sign_order(difference.numerator().sign());
    Ok(if ps == Ordering::Less { order.reverse() } else { order })
}

pub(crate) fn sign_order(sign: IntegerSign) -> Ordering {
    match sign { IntegerSign::Negative => Ordering::Less, IntegerSign::Zero => Ordering::Equal, IntegerSign::Positive => Ordering::Greater }
}
