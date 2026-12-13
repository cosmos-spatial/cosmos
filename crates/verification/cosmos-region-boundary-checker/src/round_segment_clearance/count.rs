use super::{order::Orders, query::Query};
use crate::error::{observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

/// @brief 独立确认证据的真实来源及闭端顺序，再求每个 X 低端应有的异组闭盒数。
/// @complexity N 为正直径输入数，时间 O(原输入数+N log(N+1))，暂存 O(N)。
pub(super) fn expected<'l>(query: Query<'_>, order: &Orders<'_>, ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>) -> Result<BudgetedScratch<'l, u64>> {
    let sources = order.sources.as_slice();
    let (left, right) = sources.split_at_checked(order.split).ok_or_else(rejected)?;
    for (batch, group) in query.input.into_iter().zip([left, right]) {
        let mut dense = group.iter();
        for (index, segment) in batch.iter().enumerate() {
            observe(cancel)?;
            if segment.diameter_nm != 0 {
                let source = dense.next().ok_or_else(rejected)?;
                require(source.index == index)?;
                let pad = i64::from(query.threshold) + i64::from(segment.diameter_nm);
                for axis in [0, 1] {
                    let [a, b] = segment.center.map(|p| i64::from(if axis == 0 { p.x() } else { p.y() }));
                    require(source.bounds[axis * 2] == 2 * a.min(b) - pad)?;
                    require(source.bounds[axis * 2 + 1] == 2 * a.max(b) + pad)?;
                }
            }
        }
        require(dense.next().is_none())?;
    }
    crate::closed_counts::expected(order, ledger, cancel)
}
