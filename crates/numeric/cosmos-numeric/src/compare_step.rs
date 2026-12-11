//! 降序比较一步；游标仅为调用内私有进度，不是公开恢复能力。

use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken, Result};
use crate::common::{observe, read_u32};

/// 先取消，再按规范字数或最高不同字决定次序，最多读取 256 对。
///
/// 前件：两片均规范；等长 n 时 next≤n 且 [next,n) 的两侧已经相等。
/// 异长规范数按字数排序；等长最高不同字差的绝对值至少 2^(32i)，
/// 全部更低字差至多 2^(32i)−1，故不会反转次序。
/// 仅相等才递减 next；None 保证已推进 256 对且仍有剩余，Some 为最终结论。
/// count≤start 使 stop 不下溢；active 保证 next≥1，index<n，实际读取仍 get。
/// 时间/空间 O(1)，无申请、写入输入、回调或段中取消；末步不再观察取消。
/// 游标独占，输入只读别名可共享；取消/读取错误保持已完成的准确进度。
pub(crate) fn compare_step(left: &[u32], right: &[u32], next: &mut usize, cancel: CancellationToken<'_>) -> Result<Option<Ordering>> {
    let observed = observe(cancel);
    match observed { Ok(()) => (), Err(error) => return Err(error) }
    let left_len = left.len();
    let right_len = right.len();
    let length_less = left_len < right_len;
    if length_less { return Ok(Some(Ordering::Less)); }
    let length_greater = left_len > right_len;
    if length_greater { return Ok(Some(Ordering::Greater)); }
    let start = *next;
    let small = start < 256;
    let count = if small { start } else { 256 };
    let stop = start - count;
    loop {
        let active = *next > stop;
        if !active { break; }
        let index = *next - 1;
        let left_read = read_u32(left, index);
        let a = match left_read { Ok(a) => a, Err(error) => return Err(error) };
        let right_read = read_u32(right, index);
        let b = match right_read { Ok(b) => b, Err(error) => return Err(error) };
        let value_less = a < b;
        if value_less { return Ok(Some(Ordering::Less)); }
        let value_greater = a > b;
        if value_greater { return Ok(Some(Ordering::Greater)); }
        *next = index;
    }
    let finished = *next == 0;
    if finished { Ok(Some(Ordering::Equal)) } else { Ok(None) }
}
