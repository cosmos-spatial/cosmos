//! 低到高的精确左移单段；低位零前缀也占用256字工作配额。

use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use crate::common::{observe, read_u32, write_u32};

/// 观察取消后写至多256个主体字，成功写入才推进next/carry/used。
/// 前件：非空规范input；output独占初始化，body_end=whole+input.len且在
/// output内；next≤body_end、used≤next、residual<32、carry<2^residual。
/// 未完成零前缀时carry=used=0；已完成的前缀均由本次调用链实际写入。
/// β=2^32，处理j源字后2^r A_j=Σoutput[q+t]β^t+carry·β^j，carry<2^r。
/// sum≤β·2^r−1≤2^63−1，u64移位/加法准确；low<β后缩窄，新carry仍有界。
/// r0只移0位并准确复制；索引先以长度关系核验，失配为IIV，不以panic拒绝。
/// 每调用O(1)时间/空间，无申请、旧输出读取或借用逃逸；输入共享只读，
/// output/进度独占，无公开续跑。Err不交数学值，调用方终止owner。
pub(crate) fn shl_step(input: &[u32], output: &mut [u32], whole: usize, residual: u32, body_end: usize, next: &mut usize, carry: &mut u64, used: &mut usize, cancel: CancellationToken<'_>) -> Result<bool> {
    let observed = observe(cancel);
    match observed { Ok(()) => (), Err(error) => return Err(error) }
    let n = input.len();
    let actual = output.len();
    let bad_residual = residual >= 32;
    if bad_residual { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let bad_body = body_end < whole;
    if bad_body { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let source_span = body_end - whole;
    let bad_span = source_span != n;
    if bad_span { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let bad_output = body_end > actual;
    if bad_output { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let start = *next;
    let bad_start = start > body_end;
    if bad_start { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let bad_used = *used > start;
    if bad_used { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let carry_limit = 1_u64 << residual;
    let bad_carry = *carry >= carry_limit;
    if bad_carry { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let zero_prefix = start < whole;
    if zero_prefix {
        let bad_prefix_carry = *carry != 0;
        if bad_prefix_carry { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
        let bad_prefix_used = *used != 0;
        if bad_prefix_used { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    }
    let remaining = body_end - start;
    let small = remaining < 256;
    let count = if small { remaining } else { 256 };
    let stop = start + count;
    loop {
        let active = *next < stop;
        if !active { break; }
        let index = *next;
        let is_zero = index < whole;
        let low;
        let new_carry;
        if is_zero {
            low = 0_u32;
            new_carry = 0_u64;
        } else {
            let source_index = index - whole;
            let read = read_u32(input, source_index);
            let a = match read { Ok(a) => a, Err(error) => return Err(error) };
            let a64 = a as u64;
            let old_carry = *carry;
            let shifted = a64 << residual;
            let sum = shifted + old_carry;
            let low64 = sum & 0xffff_ffff;
            low = low64 as u32;
            new_carry = sum >> 32;
        }
        let write_view = &mut *output;
        let written = write_u32(write_view, index, low);
        match written { Ok(()) => (), Err(error) => return Err(error) }
        let new_next = index + 1;
        let nonzero = low != 0;
        if nonzero { *used = new_next; }
        *next = new_next;
        *carry = new_carry;
    }
    let finished = *next == body_end;
    Ok(finished)
}
