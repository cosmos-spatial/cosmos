//! 单字除数的精确商余，供完整商余和仅求余共同使用。
use crate::{
    common::{observe, read_u32, write_u32},
    div_rem_clear::clear_div_work,
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use core::num::NonZeroU32;

/// @brief 自被除数最高字起求商余；仅求余时只返回余数的使用字数。
/// @pre 被除数是非零规范幅值。除数是非零单字。余数工作前缀完整初始化、
/// 至少一字且在输出内，商和余数相互独占且与输入分离。
/// @post 商工作前缀逐字覆盖，余数前缀高字为零，两者的许可余尾均保持。
/// @complexity N 为被除数字数，时间 O(N + 余数工作字数)，额外空间 O(1)。
/// @thread_safety 每字读取及提交前观察取消。失败只留下私有暂存，不交付数学值。
pub(crate) fn divide_word(
    dividend: &[u32],
    divisor: NonZeroU32,
    mut quotient: Option<&mut [u32]>,
    remainder: &mut [u32],
    remainder_work: usize,
    cancel: CancellationToken<'_>,
) -> Result<(usize, usize)> {
    if let Some(output) = &quotient {
        if output.len() < dividend.len() {
            return Err(Error::new(ErrorCode::InternalInvariantViolation));
        }
    }
    clear_div_work(remainder, remainder_work, cancel)?;
    let divisor = u64::from(divisor.get());
    let mut index = dividend.len();
    let mut quotient_used = 0;
    let mut rest = 0_u64;
    while index != 0 {
        observe(cancel)?;
        index -= 1;
        let word = read_u32(dividend, index)?;
        // 前缀余数小于 d。以 B=2^32 接一字后至多为 dB−1，
        // 因而 x 适合 u64，新商字小于 B，新余数仍小于 d。
        let x = (rest << 32) | u64::from(word);
        rest = x % divisor;
        observe(cancel)?;
        if let Some(output) = &mut quotient {
            let digit = (x / divisor) as u32;
            write_u32(output, index, digit)?;
            if quotient_used == 0 && digit != 0 {
                quotient_used = index + 1;
            }
        }
    }
    observe(cancel)?;
    write_u32(remainder, 0, rest as u32)?;
    Ok((quotient_used, usize::from(rest != 0)))
}
