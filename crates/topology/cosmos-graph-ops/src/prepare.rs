use cosmos_foundation::{CancellationToken, Result};
use cosmos_graph_schema::{DirectedGraphSource, DirectedTopologyCsrLayout};
use cosmos_graph_producer::build_directed_topology_csr;
use cosmos_graph_checker::{PreparedDirectedTopology, check_directed_topology_csr};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger};

/// 同一块经 Building→Producer→Frozen→独立 Checker→Prepared，不提前发布。
///
/// layout 只是请求事实，Producer、freeze 和 Checker 各自核真实条件；错误
/// 原样传播，完整失败 owner 先释放再退账。成功返回仅借 ledger 的 Prepared，
/// 不携带 Source/input 引用。最终取消由其 finish_for_return 独立观察。
/// 调用者须规划完整输入、D/Q 与控制费用。有限有向多重图保留全部 V/E、
/// 自环、平行边及孤立点；O(n+m) 时间、额外 O(1) 控制及唯一 CSR/控制块，
/// 长阶段沿既有 256 项检查点；平台申请/释放延迟无固定界，无回调或 unsafe。
pub fn prepare_directed_topology_result<'l>(
    source: &DirectedGraphSource<'_>, layout: DirectedTopologyCsrLayout,
    ledger: &'l ResourceLedger, token: CancellationToken<'_>,
) -> Result<PreparedDirectedTopology<'l>> {
    let layout_ref = &layout;
    let allocation = layout_ref.allocation_layout();
    let expected = layout_ref.element_count();
    let allocated = BudgetedBuffer::try_allocate(ledger, allocation);
    let mut owner = allocated?;
    {
        let owner_ref = &mut owner;
        let mut loan = owner_ref.loan();
        let loan_ref = &mut loan;
        let built = build_directed_topology_csr(source, loan_ref, token);
        built?;
    }
    let frozen_result = owner.freeze(expected);
    let frozen = match frozen_result {
        Ok(matched_frozen) => matched_frozen,
        Err(freeze_failure) => {
            let (freeze_error, recovered_building) = freeze_failure;
            drop(recovered_building);
            return Err(freeze_error);
        }
    };
    let checked_result = check_directed_topology_csr(source, frozen, token);
    let checked = match checked_result {
        Ok(matched_checked) => matched_checked,
        Err(check_failure) => {
            let (check_error, returned_frozen) = check_failure;
            drop(returned_frozen);
            return Err(check_error);
        }
    };
    let prepared_result = checked.try_prepare_for(source);
    match prepared_result {
        Ok(matched_prepared) => Ok(matched_prepared),
        Err(prepare_failure) => {
            let (prepare_error, returned_checked) = prepare_failure;
            drop(returned_checked);
            Err(prepare_error)
        }
    }
}
