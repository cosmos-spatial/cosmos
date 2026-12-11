use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_foundation::checked::checked_u64_to_usize;
use cosmos_graph_schema::OwnedSourceTreeCandidateView;
use cosmos_index::U64KeySource;
use super::key_step::compare_key_step;

/// 私有零游标完整比较，真实 Source 机器长度转换若矛盾为 IIV。
/// 空域仍进入一步取消观察；同源固定只读，O(n)/O(1)，无申请/共享写。
pub(super) fn compare_keys<K>(source: &U64KeySource<'_, K>,
    view: &OwnedSourceTreeCandidateView<'_, '_, '_, K>, token: CancellationToken<'_>,
) -> Result<()> {
    let bound = view.check_source(source);
    bound?;
    let n = source.len();
    let converted = checked_u64_to_usize(n);
    let count = match converted { Some(matched) => matched, None => return Err(Error::new(ErrorCode::InternalInvariantViolation)) };
    let mut next = 0;
    loop {
        let next_ref = &mut next;
        let stepped = compare_key_step(source, view, count, next_ref, token);
        let complete = stepped?;
        if complete { return Ok(()); }
    }
}
