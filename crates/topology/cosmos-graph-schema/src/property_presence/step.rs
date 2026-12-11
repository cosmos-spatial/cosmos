use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use crate::common::observe;
use super::read::read_presence;

/// 生产构造器共用的至多256项验证步骤，空输入也先观察一次取消。
///
/// 不变量为游标之前全属0/1及0≤at≤end≤count；只有当前标记合法才推进。
/// 取消不推进游标；坏标记CandidateRejected，游标越界IIV。非空步严格推进，
/// 由上述界保证减法/步末相加/递增不回绕；最坏256次读取、额外空间O(1)。
/// 独占借用游标，只读present，无申请、回调或共享写入，不承诺物理响应时延。
pub(crate) fn check_presence_step(present: &[u8], cursor: &mut usize, cancel: CancellationToken<'_>) -> Result<bool> {
    let observed = observe(cancel);
    observed?;
    let count = present.len();
    let mut at = *cursor;
    let mut invalid = at > count;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let remaining = count - at;
    let long_chunk = remaining > 256;
    let chunk = if long_chunk { 256 } else { remaining };
    let end = at + chunk;
    let mut active = at < end;
    while active {
        let fetched = read_presence(present, at);
        let marker = fetched?;
        invalid = marker > 1;
        if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
        at += 1;
        *cursor = at;
        active = at < end;
    }
    let complete = at == count;
    Ok(complete)
}
