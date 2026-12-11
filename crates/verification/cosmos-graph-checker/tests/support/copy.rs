use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::LoanBuffer;
use super::common::{observe, read64};

/// 经真实 append 复制全部独立手列 fixture，不生成或修正 CSR。
/// O(W)/O(1)，W为实际输入长度；每步有界，失败保持真实初始化前缀。
pub fn copy_fixture(input: &[u64], loan: &mut LoanBuffer<'_, u64>, token: CancellationToken<'_>) -> Result<()> {
    let mut next: usize = 0;
    loop {
        let next_ref = &mut next;
        let loan_ref = &mut *loan;
        let stepped = copy_step(input, loan_ref, next_ref, token);
        let complete = stepped?;
        if complete { return Ok(()); }
    }
}

/// 先观察取消，每步最多256项，成功 append 后才推进 next。
/// next 由 copy_fixture 零初态连续推进；越界 IIV，申请/生命周期仍归 owner。
/// O(256)/O(1)，无申请、闭包、格式化、断言或共享写入。
pub fn copy_step(input: &[u64], loan: &mut LoanBuffer<'_, u64>, next: &mut usize, token: CancellationToken<'_>) -> Result<bool> {
    let observed = observe(token);
    observed?;
    let count = input.len();
    let mut at = *next;
    let invalid = at > count;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let remaining = count - at;
    let long_chunk = remaining > 256;
    let chunk = if long_chunk { 256 } else { remaining };
    let end = at + chunk;
    let mut active = at < end;
    while active {
        let numeric = read64(input, at);
        let value = numeric?;
        let loan_ref = &mut *loan;
        let written = loan_ref.append(value);
        written?;
        at += 1;
        *next = at;
        active = at < end;
    }
    let complete = at == count;
    Ok(complete)
}
