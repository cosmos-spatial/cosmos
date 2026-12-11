use cosmos_foundation::{CancellationToken, Result};
use cosmos_graph_schema::SourceTreeCandidateView;
use cosmos_index::U64KeySource;
use cosmos_memory::{Building, Frozen};
use cosmos_runtime::BudgetedBuffer;
use crate::common::observe;
use super::{arithmetic::{to_u64, add64}, marks::prepare_marks, scan::scan_loop};

/// 每次从新的完整 reset 与 cursor0 开始；原 Frozen 全程只读。
///
/// 入口取消优先，随后解码精确 shape；失败不签发资格。所有 View/Ready/Loan
/// 借用在返回前结束，调用者随后才能移动/释放 owner。空域也 reset 和观察。
/// 时间 O(n)、位图 ceil((P+n)/8) 字节、额外控制 O(1)，无申请或共享写。
pub(super) fn verify_frozen<K>(source: &U64KeySource<'_, K>,
    candidate: &BudgetedBuffer<'_, u64, Frozen>, scratch: &mut BudgetedBuffer<'_, u8, Building>,
    token: CancellationToken<'_>,
) -> Result<()> {
    let operation = observe(token);
    operation?;
    let packed = candidate.as_slice();
    let decoded = SourceTreeCandidateView::from_packed(source, packed, token);
    let view = decoded?;
    let view_ref = &view;
    let verified = verify_view(source, view_ref, scratch, token);
    verified
}

/// 对实际同源 View 独立重置位图并完整扫描；旧/新拥有路径共用本私有核。
/// 先观察取消与来源身份，空域也reset/scan；O(n)时间/O(1)控制，无申请、
/// 生产依赖或候选写入。全部Ready/Loan返回前结束，不签发或转移owner。
pub(super) fn verify_view<K>(source: &U64KeySource<'_, K>,
    view: &SourceTreeCandidateView<'_, '_, '_, K>, scratch: &mut BudgetedBuffer<'_, u8, Building>,
    token: CancellationToken<'_>,
) -> Result<()> {
    let mut operation = observe(token);
    operation?;
    operation = view.check_source(source);
    operation?;
    let n = source.len();
    let count = view.node_count();
    let mut numeric = to_u64(count);
    let nodes = numeric?;
    let mut parents = 0;
    let nonempty = nodes != 0;
    if nonempty { parents = nodes - 1; }
    numeric = add64(parents, n);
    let bits = numeric?;
    let prepared = prepare_marks(scratch, bits, token);
    let mut ready = prepared?;
    {
        let ready_ref = &mut ready;
        operation = scan_loop(view, n, nodes, parents, ready_ref, token);
    }
    drop(ready);
    operation
}
