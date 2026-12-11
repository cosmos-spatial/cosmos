use cosmos_foundation::{CancellationToken, Result};
use cosmos_graph_schema::OwnedSourceTreeCandidateView;
use cosmos_index::U64KeySource;
use cosmos_memory::{Building, Frozen};
use cosmos_runtime::BudgetedBuffer;
use super::{keys::compare_keys, super::verify::verify_view};

/// 同一完整 Frozen 先逐出现比较所有键，再独立完整检查其树尾。
/// 不调用 Producer，不迁移临时块认证；返回前所有 View/Loan 均结束。
/// n为源数，O(n)时间/O(1)控制，scratch完整reset由旧私有验证承担；
/// 取消/容量/拒绝如实传播，无申请、写候选、重绑或共享写状态。
pub(super) fn verify_owned_frozen<K>(source: &U64KeySource<'_, K>,
    candidate: &BudgetedBuffer<'_, u64, Frozen>, scratch: &mut BudgetedBuffer<'_, u8, Building>,
    token: CancellationToken<'_>,
) -> Result<()> {
    let packed = candidate.as_slice();
    let decoded = OwnedSourceTreeCandidateView::from_packed(source, packed, token);
    let view = decoded?;
    let view_ref = &view;
    let keys = compare_keys(source, view_ref, token);
    keys?;
    let decoded_tree = view_ref.tree_view(token);
    let tree = decoded_tree?;
    let tree_ref = &tree;
    let verified = verify_view(source, tree_ref, scratch, token);
    verified
}
