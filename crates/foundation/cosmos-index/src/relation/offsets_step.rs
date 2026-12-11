use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use crate::u64_common::{observe, read_u64};

/// 先取消，再验证至多256个边界；失败项不推进游标或 previous。
///
/// 前件：首项已核0，1<=next<=offsets.len，previous 是此前最后通过的值。
/// 每次成功保持全部已过边界不降且<=total；错误候选返回 CandidateRejected，
/// 私有游标前件破坏为 IIV。整数精确，O(256)时间/O(1)空间，无分配、
/// 回调或共享写；只改调用方独占游标，不修改表，不形成视图或延长借用。
pub(super) fn offsets_step(
    offsets: &[u64], total: u64, next: &mut usize, previous: &mut u64,
    cancel: CancellationToken<'_>,
) -> Result<bool> {
    let operation = observe(cancel); operation?;
    let count = offsets.len();
    let mut at = *next;
    let mut invalid = at < 1;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    invalid = at > count;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let remaining = count - at;
    invalid = remaining < 256;
    let chunk = if invalid { remaining } else { 256 };
    let end = at + chunk;
    let mut more = at < end;
    while more {
        let previous_value = *previous;
        let read = read_u64(offsets, at);
        let value = read?;
        invalid = value < previous_value;
        if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
        invalid = value > total;
        if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
        *previous = value;
        at += 1;
        *next = at;
        more = at < end;
    }
    let finished = at == count;
    Ok(finished)
}
