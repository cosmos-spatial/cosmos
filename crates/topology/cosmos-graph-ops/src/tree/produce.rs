use cosmos_foundation::{CancellationToken, Result};
use cosmos_graph_schema::SourceTreeLayout;
use cosmos_graph_producer::build_source_tree;
use cosmos_index::U64KeySource;
use cosmos_memory::{Building, Frozen};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger};

/// 真实申请后经07B完整构造，结束Loan才封存；所有失败归还实际存储。
/// 布局来自同一Source规模；07B成功后初始化长度等于element_count，排除
/// 正常freeze失败，仍完整处理返回的(error,Building)。n为源数，时间O(n)、
/// 控制O(1)，动态块仅为真实完整u64请求。无重试/新签发/unsafe或共享写。
pub(super) fn produce<'l, K>(source: &U64KeySource<'_, K>, layout: SourceTreeLayout,
    ledger: &'l ResourceLedger, token: CancellationToken<'_>,
) -> Result<BudgetedBuffer<'l, u64, Frozen>> {
    let layout_ref = &layout;
    let allocation = layout_ref.allocation_layout();
    let allocated = BudgetedBuffer::<u64, Building>::try_allocate(ledger, allocation);
    let mut building = allocated?;
    let built = {
        let owner_ref = &mut building;
        let mut loan = owner_ref.loan();
        let loan_ref = &mut loan;
        let operation = build_source_tree(source, loan_ref, token);
        operation
    };
    if let Err(build_error) = built {
        drop(building);
        return Err(build_error);
    }
    let expected = layout_ref.element_count();
    let frozen_result = building.freeze(expected);
    match frozen_result {
        Ok(matched_frozen) => Ok(matched_frozen),
        Err(freeze_failure) => {
            let (freeze_error, recovered) = freeze_failure;
            drop(recovered);
            Err(freeze_error)
        }
    }
}
