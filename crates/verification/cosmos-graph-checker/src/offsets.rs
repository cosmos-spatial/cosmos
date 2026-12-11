use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_graph_schema::TopologyCsrCandidateView;
use crate::common::observe;

/// 顺序检查全部 n+1 边界；跨步保留 prior，成功才完成首末/单调/范围证明。
/// O(n)/O(1)，空图仍扫描唯一 offset0；无申请、回调或共享写入。
pub(crate) fn offsets_loop(view: &TopologyCsrCandidateView<'_, '_, '_>, n: u64, m: u64, token: CancellationToken<'_>) -> Result<()> {
    let mut next = 0;
    let mut previous = 0;
    loop {
        let next_ref = &mut next;
        let previous_ref = &mut previous;
        let stepped = offsets_step(view, n, m, next_ref, previous_ref, token);
        let complete = stepped?;
        if complete { return Ok(()); }
    }
}

/// 每步先观察取消，再检查至多 256 个边界；成功边界才推进唯一游标。
///
/// 前件为同一已解码 View、真实 n/m、由 loop 零初态连续推进的私有状态；
/// Layout 已证 n+1 可表示。首值必须0、末值必须m、全部在[0,m]且单调。
/// 候选违反返回 CandidateRejected，私有进度超域返回 IIV；时间 O(256)、
/// 控制空间 O(1)，不申请或改写候选，已确认错误不追补取消。
pub(crate) fn offsets_step(view: &TopologyCsrCandidateView<'_, '_, '_>, n: u64, m: u64, next: &mut u64, previous: &mut u64, token: CancellationToken<'_>) -> Result<bool> {
    let operation = observe(token);
    operation?;
    let limit = n + 1;
    let mut at = *next;
    let mut prior = *previous;
    let mut invalid = at > limit;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let remaining = limit - at;
    let long_chunk = remaining > 256;
    let chunk = if long_chunk { 256 } else { remaining };
    let end = at + chunk;
    let mut active = at < end;
    while active {
        let numeric = view.offset_value(at);
        let value = numeric?;
        invalid = value > m;
        if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
        let first = at == 0;
        if first {
            invalid = value != 0;
            if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
        } else {
            invalid = value < prior;
            if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
        }
        let last = at == n;
        if last {
            invalid = value != m;
            if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
        }
        prior = value;
        at += 1;
        *next = at;
        *previous = prior;
        active = at < end;
    }
    let complete = at == limit;
    Ok(complete)
}
