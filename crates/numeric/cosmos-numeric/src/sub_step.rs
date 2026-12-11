//! 精确非负减法的单个有界段；进度只在本次私有候选内有效。

use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use crate::common::{observe, read_u32, write_u32};

/// 先观察取消，再写至多256个低字，不形成完整结果视图。
/// 前件为规范 A≥B、足够初始化的独占输出，next≤n、used≤next、borrow≤1；
/// n=left.len。β=2^32，完成 i 字满足 A_i−B_i=O_i−borrow·β^i，used 为
/// 本次已写最高非零字加一。b+borrow 可等于 β，必须完整保留在 u64；
/// a+β≤2β−1，比较保证分支减法非负，得到 low<β 后精确转 u32。
/// start≤n 且 count≤n−start 保证 stop≤n；仅右输入范围外补数学零，
/// 实际读取/写入失配为 IIV。写成功才更新 next/borrow/used，旧输出不读。
/// O(1) 时间/空间，无申请；输入可共享只读别名，输出和进度独占。
/// Err 不交付数值，调用方终止 owner，不改 token 续跑；256非时延保证。
pub(crate) fn sub_step(left: &[u32], right: &[u32], output: &mut [u32], next: &mut usize, borrow: &mut u64, used: &mut usize, cancel: CancellationToken<'_>) -> Result<bool> {
    let observed = observe(cancel);
    match observed { Ok(()) => (), Err(error) => return Err(error) }
    let n = left.len();
    let right_len = right.len();
    let start = *next;
    let bad_right = right_len > n;
    if bad_right { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let bad_start = start > n;
    if bad_start { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let bad_used = *used > start;
    if bad_used { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let bad_borrow = *borrow > 1;
    if bad_borrow { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let remaining = n - start;
    let small = remaining < 256;
    let count = if small { remaining } else { 256 };
    let stop = start + count;
    loop {
        let active = *next < stop;
        if !active { break; }
        let index = *next;
        let left_read = read_u32(left, index);
        let a = match left_read { Ok(a) => a, Err(error) => return Err(error) };
        let has_right = index < right_len;
        let right_read = if has_right { read_u32(right, index) } else { Ok(0) };
        let b = match right_read { Ok(b) => b, Err(error) => return Err(error) };
        let a64 = a as u64;
        let b64 = b as u64;
        let old_borrow = *borrow;
        let sub = b64 + old_borrow;
        let needs_borrow = a64 < sub;
        let low64;
        let new_borrow;
        if needs_borrow {
            let augmented = a64 + 0x1_0000_0000_u64;
            low64 = augmented - sub;
            new_borrow = 1_u64;
        } else {
            low64 = a64 - sub;
            new_borrow = 0_u64;
        }
        let low = low64 as u32;
        let write_view = &mut *output;
        let written = write_u32(write_view, index, low);
        match written { Ok(()) => (), Err(error) => return Err(error) }
        let new_next = index + 1;
        let nonzero = low != 0;
        if nonzero { *used = new_next; }
        *next = new_next;
        *borrow = new_borrow;
    }
    let finished = *next == n;
    Ok(finished)
}
