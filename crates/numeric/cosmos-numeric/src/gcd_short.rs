//! 以定宽整数接续可精确装入四个字的 Euclid 尾段。

use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

use crate::common::{observe, write_u32};

/// 从已初始化工作槽装入准确前缀。至多四字，移位拼接保留全部位。
/// 前缀越界时返回 IIV。额外空间 O(1)，无分配或共享写。
fn pack(source: &[u32], used: usize) -> Result<u128> {
    let words = source.get(..used)
        .ok_or_else(|| Error::new(ErrorCode::InternalInvariantViolation))?;
    let mut value = 0_u128;
    for word in words.iter().rev() {
        value = (value << 32) | u128::from(*word);
    }
    Ok(value)
}

/// 写回准确规范前缀并返回字数。调用方提供独占的完整 X 槽。
/// 先观察取消，后核实际写入长度。取消或长度不足时槽保持原样。
/// 至多四字，额外空间 O(1)，没有分配，写入前缀之外的内容保持原样。
pub(crate) fn finish_short(value: u128, output: &mut [u32], cancel: CancellationToken<'_>) -> Result<usize> {
    observe(cancel)?;
    let used = (u128::BITS - value.leading_zeros()).div_ceil(u32::BITS) as usize;
    if used > output.len() {
        return Err(Error::new(ErrorCode::InternalInvariantViolation));
    }
    let mut remaining = value;
    for index in 0..used {
        write_u32(output, index, remaining as u32)?;
        remaining >>= u32::BITS;
    }
    Ok(used)
}

/// @brief 精确求余至 Y 为零，把正 GCD 写入 X 的规范前缀。
/// @pre X/Y 的 used 前缀规范且各至多四字，Y 非零。X 槽完整初始化，
/// 容量可容纳两输入中较大的字数。X 独占，Y 只读。
/// @post 只改写结果 used 前缀，保留 X 的其余内容；Y 保持原样。
/// @complexity O(t) 时间，t 为尾段 Euclid 轮数，额外空间 O(1)。无分配。
/// @thread_safety 入尾已观察取消。每轮及写回前再次观察；错误直接传播。
pub(crate) fn gcd_short(
    x: &mut [u32],
    y: &[u32],
    x_used: usize,
    y_used: usize,
    cancel: CancellationToken<'_>,
) -> Result<usize> {
    let mut left = pack(x, x_used)?;
    let mut right = pack(y, y_used)?;
    // 非零除数时 r<Y，gcd(X,Y)=gcd(Y,r)，已进入的位宽不会增长。
    while right != 0 && (left | right) > u128::from(u64::MAX) {
        observe(cancel)?;
        let rest = left % right;
        left = right;
        right = rest;
    }
    // Y 非零才降到 u64。若上一轮整除，最终 X 仍可能超过 64 位。
    if right != 0 {
        let mut a = left as u64;
        let mut b = right as u64;
        while b != 0 {
            observe(cancel)?;
            let rest = a % b;
            a = b;
            b = rest;
        }
        left = u128::from(a);
    }
    finish_short(left, x, cancel)
}
