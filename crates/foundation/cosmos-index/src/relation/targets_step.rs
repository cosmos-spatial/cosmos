use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use crate::u64_common::{observe, read_u64};

/// 先取消，再检查至多256个目标值，值严格小于 target_len 才推进游标。
///
/// 前件 next<=targets.len；成功保留此前全部目标均在域内的不变式，失败项
/// 不推进。候选越界为 CandidateRejected，私有游标前件破坏为 IIV。
/// O(256)时间/O(1)空间，精确整数，无分配、回调或共享写；仅修改独占
/// 游标，表与域只读，不返回位置或视图，末项完成不迟到轮询。
pub(super) fn targets_step(
    targets: &[u64], target_len: u64, next: &mut usize, cancel: CancellationToken<'_>,
) -> Result<bool> {
    let operation = observe(cancel); operation?;
    let count = targets.len();
    let mut at = *next;
    let mut invalid = at > count;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let remaining = count - at;
    invalid = remaining < 256;
    let chunk = if invalid { remaining } else { 256 };
    let end = at + chunk;
    let mut more = at < end;
    while more {
        let read = read_u64(targets, at);
        let value = read?;
        invalid = value >= target_len;
        if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
        at += 1;
        *next = at;
        more = at < end;
    }
    let finished = at == count;
    Ok(finished)
}
