//! u64 全域的完整十进制；无格式化 trait、locale 或动态存储。

use crate::FormationFailure as F;
use super::{storage::Line, bytes::{line_append, write_byte}};

/// 以最多20步除10/取余形成完整数值，再一次追加数字前缀。
///
/// 至少执行一次，零形成单字节0。余数恒在0～9，窄化及加'0'可表示。
/// 每次先 checked_sub 再写入，成功前缀通过受检get取得；不以panic处理失败。
/// 当前线程独占行暂存，不保留借用；时间 O(d)、额外空间 O(20)，d<=20。
pub(crate) fn line_decimal(line: &mut Line, mut value: u64) -> Result<(), F> {
    let mut digits = [0u8; 20];
    let mut cursor = 20usize;
    let mut next;
    let mut remainder;
    let mut digit;
    let mut checked;
    let mut step;
    let mut done;
    loop {
        remainder = value % 10;
        digit = b'0' + remainder as u8;
        checked = cursor.checked_sub(1);
        next = match checked {
            Some(next) => next,
            None => return Err(F::ArithmeticCapacity),
        };
        let write_view: &mut [u8] = &mut digits;
        step = write_byte(write_view, next, digit);
        match step {
            Ok(()) => {}
            Err(_) => return step,
        }
        cursor = next;
        value /= 10;
        done = value == 0;
        if done { break; }
    }
    let range = cursor..20;
    let view: &[u8] = &digits;
    let selected = view.get(range);
    let prefix = match selected {
        Some(prefix) => prefix,
        None => return Err(F::StorageInvariant),
    };
    step = line_append(line, prefix);
    step
}
