use super::query::Query;
use crate::error::{capacity_error, observe};
use cosmos_foundation::{CancellationToken, Result};
pub(super) use crate::closed_boxes::{Orders, Source};
use cosmos_region_boundary::round_segment_clearance::RoundSegment;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

impl<'a> Orders<'a> {
    /// @brief 建立两轴闭端顺序及两棵同秩域活动树。任一侧无正直径时返回空。
    /// @pre 输入端点均在 P0，直径及阈值均为 u32 整纳米。
    /// @complexity N 为原输入数，时间 O(N log(N+1))，受控暂存 O(N)。
    pub(super) fn build(query: Query<'_>, ledger: &'a ResourceLedger, cancel: CancellationToken<'_>) -> Result<Option<Self>> {
        let mut counts = [0usize; 2];
        for (side, batch) in query.input.into_iter().enumerate() {
            for segment in batch {
                observe(cancel)?;
                counts[side] += usize::from(segment.diameter_nm != 0);
            }
            if counts[side] == 0 { return Ok(None); }
        }
        let sources_count = counts[0].checked_add(counts[1]).ok_or_else(capacity_error)?;
        let mut sources = BudgetedScratch::try_allocate(ledger, sources_count)?;
        for input in query.input {
            for (index, &segment) in input.iter().enumerate() {
                observe(cancel)?;
                if segment.diameter_nm != 0 {
                    sources.push(Source { index, bounds: bounds(segment, query.threshold) })?;
                }
            }
        }
        Self::from_sources(sources, counts[0], ledger, cancel).map(Some)
    }
}

/// 双倍坐标避免把半纳米半径量化。两侧各扩 d+T，端点绝对值至多 10,589,934,590。
pub(super) fn bounds(segment: RoundSegment, threshold: u32) -> [i64; 4] {
    let [a, b] = segment.center;
    let margin = i64::from(segment.diameter_nm) + i64::from(threshold);
    [
        2 * i64::from(a.x().min(b.x())) - margin,
        2 * i64::from(a.x().max(b.x())) + margin,
        2 * i64::from(a.y().min(b.y())) - margin,
        2 * i64::from(a.y().max(b.y())) + margin,
    ]
}
