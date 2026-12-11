use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_graph_schema::OwnedSourceTreeCandidateView;
use cosmos_index::U64KeySource;
use crate::common::observe;
use super::super::arithmetic::to_u64;

/// 先取消、最多256个精确比较；成功一个才推进游标，错键 CandidateRejected。
/// count来自同源完整View，next从0连续推进；同值出现仍逐序号比较。
/// O(min(剩余,256))/O(1)，无申请/候选写入/共享写，取消保留已完成游标。
pub(super) fn compare_key_step<K>(source: &U64KeySource<'_, K>,
    view: &OwnedSourceTreeCandidateView<'_, '_, '_, K>, count: usize, next: &mut usize,
    token: CancellationToken<'_>,
) -> Result<bool> {
    let observed = observe(token);
    observed?;
    let mut at = *next;
    let invalid = at > count;
    if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let remaining = count - at;
    let long = remaining > 256;
    let chunk = if long { 256 } else { remaining };
    let end = at + chunk;
    let mut active = at < end;
    while active {
        let converted = to_u64(at);
        let index64 = converted?;
        let located = source.position(index64);
        let position = located?;
        let expected_result = source.read(position);
        let expected = expected_result?;
        let actual_result = view.key_value(at);
        let actual = actual_result?;
        let mismatch = expected != actual;
        if mismatch { return Err(Error::new(ErrorCode::CandidateRejected)); }
        at += 1;
        *next = at;
        active = at < end;
    }
    let complete = at == count;
    Ok(complete)
}
