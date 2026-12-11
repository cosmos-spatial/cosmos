//! 有界非负整数的精确计算；`None` 表示数学未定义或目标类型不可表示。
//!
//! 本模块不把失败改成零或正常未命中。全部操作的时间、额外空间均为 O(1)，
//! 无分配、回调、借用存活或共享可变状态，不以 panic 表达正常非法参数。

/// 对 `a`、`b` 返回精确和；数学和超出 `u64::MAX` 时返回 `None`。
///
/// 输入覆盖全部 `u64`；成功当且仅当 `b <= u64::MAX - a`。
/// 时间、额外空间 O(1)，无外部生命周期或并发前件。
pub fn checked_add(a: u64, b: u64) -> Option<u64> {
    a.checked_add(b)
}

/// 对 `a`、`b` 返回精确差；`b > a` 时返回 `None`。
///
/// 成功值是非负数学整数 `a-b`。时间、额外空间 O(1)，无外部生命周期或并发前件。
pub fn checked_sub(a: u64, b: u64) -> Option<u64> {
    a.checked_sub(b)
}

/// 对 `a`、`b` 返回精确积；数学积超出 `u64::MAX` 时返回 `None`。
///
/// 零乘法返回 `Some(0)`。时间、额外空间 O(1)，无外部生命周期或并发前件。
pub fn checked_mul(a: u64, b: u64) -> Option<u64> {
    a.checked_mul(b)
}

/// 对分子 `n` 和分母 `d` 返回数学商向上取整；`d == 0` 时返回 `None`。
///
/// 直接使用商与非零余数标志，避免先计算可能溢出的 `n+d-1`。
/// `d==1` 时无需补一；`d>=2` 时商不超过 `u64::MAX/2`，补一受检。
/// 时间、额外空间 O(1)，无外部生命周期或并发前件。
pub fn checked_ceil_div(n: u64, d: u64) -> Option<u64> {
    if d == 0 {
        return None;
    }
    (n / d).checked_add(u64::from(n % d != 0))
}

/// 返回不小于 `n` 的最小 `a` 倍数；`a==0` 或结果不可表示时返回 `None`。
///
/// `a` 可为任意正整数，包括非二幂；本函数不说明实际分配器是否支持该对齐。
/// 非零余数 `r<a` 保证差 `a-r` 有定义，再受检求和；零余数保持原值。
/// 时间、额外空间 O(1)，无外部生命周期或并发前件。
pub fn checked_align_up(n: u64, a: u64) -> Option<u64> {
    if a == 0 {
        return None;
    }
    let remainder = n % a;
    if remainder == 0 {
        Some(n)
    } else {
        n.checked_add(a - remainder)
    }
}

/// 仅当 `n` 可由本机 `usize` 精确表示时转换，否则返回 `None`。
///
/// 不将本机等宽关系外推至其他平台。时间、额外空间 O(1)，无生命周期或并发前件。
pub fn checked_u64_to_usize(n: u64) -> Option<usize> {
    usize::try_from(n).ok()
}

/// 仅当 `n` 可由 `u64` 精确表示时转换，否则返回 `None`。
///
/// 不将本机等宽关系外推至其他平台。时间、额外空间 O(1)，无生命周期或并发前件。
pub fn checked_usize_to_u64(n: usize) -> Option<u64> {
    u64::try_from(n).ok()
}

/// 核验总长 `total` 中从 `offset` 开始、长度 `count` 的范围并返回末端。
///
/// 仅在 `offset<=total` 且 `count<=total-offset` 时返回精确的 `offset+count`，
/// 其余返回 `None`；允许 `offset==total && count==0` 的末端空范围。
/// 时间、额外空间 O(1)，不建立借用或来源认证，无外部生命周期或并发前件。
pub fn checked_subrange(total: u64, offset: u64, count: u64) -> Option<u64> {
    if offset > total || count > total - offset {
        return None;
    }
    offset.checked_add(count)
}
