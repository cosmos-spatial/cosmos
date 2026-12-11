//! 在现有余数工作区直接形成必小于除数的高位前缀。
use crate::common::{observe, read_u32, write_u32};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result, checked::checked_u64_to_usize};

/// 初始化精确的 R=u≫discard，返回规范使用字数。
/// u 为非零规范幅值，discard+keep 等于 u 的位长且 keep>0。
/// R 前 remainder_work 字已清零且完整初始化，独占且与 u 分离。
/// 每段至多写 256 字并在段首观察取消。失败只留下私用暂存。
/// 成功时仅覆写 R 的低 ceil(keep/32) 字，工作前缀的高字保持零。
/// 时间 O(ceil(keep/32))，额外空间 O(1)，无申请或共享可写状态。
pub(crate) fn init_div_prefix(
    dividend: &[u32],
    discard: u64,
    keep: u64,
    remainder: &mut [u32],
    remainder_work: usize,
    cancel: CancellationToken<'_>,
) -> Result<usize> {
    let used = match checked_u64_to_usize(1 + (keep - 1) / 32) {
        Some(used) if used <= remainder_work => used,
        _ => return Err(Error::new(ErrorCode::InternalInvariantViolation)),
    };
    let mut source = match checked_u64_to_usize(discard / 32) {
        Some(source) => source,
        None => return Err(Error::new(ErrorCode::InternalInvariantViolation)),
    };
    let shift = (discard % 32) as u32;
    let words = dividend.len();
    let mut target = 0;
    while target < used {
        observe(cancel)?;
        let left = used - target;
        let count = if left < 256 { left } else { 256 };
        let stop = target + count;
        while target < stop {
            let lower = read_u32(dividend, source)?;
            // 低字存在，故递增后至多到达输入尾；尾外的高字按零处理。
            // 对齐时只取低字，避免移位量为 32。
            source += 1;
            let mut word = lower >> shift;
            if shift != 0 && source < words {
                word |= read_u32(dividend, source)? << (32 - shift);
            }
            write_u32(remainder, target, word)?;
            target += 1;
        }
    }
    Ok(used)
}
