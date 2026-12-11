use crate::{
    EventMerge, SourceDirection,
    overlap_preflight::{invalid, observe},
};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};

/// @brief 逐原子开边统计选中输入的真实覆盖，保留方向。
/// @pre 归属表已覆盖原事件批的全部轮廓，贡献槽已取该批原子边数的前缀。
/// @post 每条边的值为 0 或唯一出现的方向。只要出现第二次便拒绝，无法相消。
/// @complexity O(A+J)，A 为原子边数，J 为全部原始覆盖出现数。
pub(super) fn collect_deltas(
    events: &EventMerge<'_, '_, '_, '_, '_>,
    contour_owners: &[usize],
    input: usize,
    deltas: &mut [i8],
    cancel: CancellationToken<'_>,
) -> Result<()> {
    for (atom, delta) in deltas.iter_mut().enumerate() {
        observe(cancel)?;
        *delta = 0;
        for (source, direction) in events.edge_sources(atom).ok_or_else(invalid)? {
            observe(cancel)?;
            let contour = events.source(source).ok_or_else(invalid)?.contour();
            if contour_owners[contour] == input {
                if *delta != 0 {
                    return Err(Error::new(ErrorCode::CandidateRejected));
                }
                *delta = relative_delta(1, direction);
            }
        }
    }
    Ok(())
}

/// 贡献只取 −1、0、+1。沿反向半边读取时，左右面互换。
pub(super) fn relative_delta(delta: i8, direction: SourceDirection) -> i8 {
    match direction {
        SourceDirection::Forward => delta,
        SourceDirection::Reverse => -delta,
    }
}
