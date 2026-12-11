use cosmos_foundation::{CancellationToken, Result};
use cosmos_graph_schema::SourceTreeCandidateView;
use cosmos_graph_producer::build_owned_source_tree;
use cosmos_index::U64KeySource;
use cosmos_memory::{Building, Frozen};
use cosmos_runtime::BudgetedBuffer;

/// 同步借同源临时View及独占final Loan；返回前两借用结束，不移贴认证。
/// O(n)时间/O(1)控制，无新申请、回调或共享写，失败保留真实已初始化前缀。
pub(super) fn copy_temporary<K>(source: &U64KeySource<'_, K>, temporary: &BudgetedBuffer<'_, u64, Frozen>,
    final_building: &mut BudgetedBuffer<'_, u64, Building>, token: CancellationToken<'_>,
) -> Result<()> {
    let packed = temporary.as_slice();
    let decoded = SourceTreeCandidateView::from_packed(source, packed, token);
    let view = decoded?;
    let view_ref = &view;
    let mut loan = final_building.loan();
    let loan_ref = &mut loan;
    let built = build_owned_source_tree(source, view_ref, loan_ref, token);
    built
}
