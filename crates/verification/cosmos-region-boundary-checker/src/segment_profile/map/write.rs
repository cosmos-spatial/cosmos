use super::{collect::Ordered, path::Batch};
use crate::error::cancel_at;
use cosmos_foundation::{CancellationToken, ErrorStage, Result};
use cosmos_memory::Frozen;
use cosmos_region_boundary::clearance_map;
use cosmos_runtime::{BudgetedBuffer, ResourceLedger};

/// 只向生成端借出本次已核销的组、代表参数编码和来源值，不提供签发或改写权限。
pub(super) fn build<'l, S: Batch>(
    table: &Ordered<'_, S>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedBuffer<'l, u64, Frozen>> {
    clearance_map::build(
        table.groups(), table.occurrences(), S::WIDTH,
        |i| {
            let (start, ids, t) = table.group(i)?;
            Ok((start, ids, S::encode(t)?))
        },
        |id| {
            let knot = table.knot(id)?;
            Ok((table.before(id)?, knot.at, knot.after))
        },
        ledger, cancel,
    ).map_err(cancel_at(ErrorStage::CandidateConstruction))
}
