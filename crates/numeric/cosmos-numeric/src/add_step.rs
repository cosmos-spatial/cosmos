//! 精确加法的单个有界段；进度仅为调用内私有状态，不提供失败续跑。

use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use crate::common::{observe, read_u32, write_u32};

/// 先观察取消，再处理至多 256 个低字；不补末 carry，不构造数值视图。
/// 前件为规范输入、足够初始化输出、next≤n、used≤next、carry∈{0,1}；
/// n=max 输入字数。已完成 i 字满足低 i 字输入和等于已写输出和加 carry·β^i，
/// β=2^32；used 是已写最高非零位置加一。实际读写仍受检，失配为 IIV。
/// u64 的 sum≤2^33−1，掩码缩窄与右移均精确；写成功后才推进三个状态。
/// count≤n−start 保证 stop≤n；仅范围外输入补数学零，不掩盖实际读取错误。
/// 时间/空间 O(1)，无申请；输入只读可别名，输出和进度排他且只在调用内。
/// Err 不提供完整结果，调用方不得改 token 续跑或消费半成品；256 非时延承诺。
pub(crate) fn add_step(left: &[u32], right: &[u32], output: &mut [u32], next: &mut usize, carry: &mut u64, used: &mut usize, cancel: CancellationToken<'_>) -> Result<bool> {
    let observed = observe(cancel);
    match observed { Ok(()) => (), Err(error) => return Err(error) }
    let left_len = left.len();
    let right_len = right.len();
    let left_longer = left_len > right_len;
    let n = if left_longer { left_len } else { right_len };
    let start = *next;
    let bad_start = start > n;
    if bad_start { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let bad_used = *used > start;
    if bad_used { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let bad_carry = *carry > 1;
    if bad_carry { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let remaining = n - start;
    let small = remaining < 256;
    let count = if small { remaining } else { 256 };
    let stop = start + count;
    loop {
        let active = *next < stop;
        if !active { break; }
        let index = *next;
        let has_left = index < left_len;
        let left_read = if has_left { read_u32(left, index) } else { Ok(0) };
        let a = match left_read { Ok(a) => a, Err(error) => return Err(error) };
        let has_right = index < right_len;
        let right_read = if has_right { read_u32(right, index) } else { Ok(0) };
        let b = match right_read { Ok(b) => b, Err(error) => return Err(error) };
        let a64 = a as u64;
        let b64 = b as u64;
        let old_carry = *carry;
        let pair = a64 + b64;
        let sum = pair + old_carry;
        let low64 = sum & 0xffff_ffff;
        let low = low64 as u32;
        let new_carry = sum >> 32;
        let write_view = &mut *output;
        let written = write_u32(write_view, index, low);
        match written { Ok(()) => (), Err(error) => return Err(error) }
        let new_next = index + 1;
        let nonzero = low != 0;
        if nonzero { *used = new_next; }
        *next = new_next;
        *carry = new_carry;
    }
    let finished = *next == n;
    Ok(finished)
}
