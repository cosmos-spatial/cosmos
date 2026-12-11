use cosmos_graph_schema::{DirectedRenumberingRequest,DirectedRenumberedGraphCandidateView,DirectedGraphSource,OriginalSourceKind};
use cosmos_index::Domain;
use cosmos_memory::{Frozen,SharedBuffer};
use cosmos_runtime::{BudgetedBuffer,PreparedResult};

/// 仅由同Frozen全字段检查签发；保存同一Request对象身份及原载荷责任。
/// 没有任意构造、复制或可写出口；Drop沿Budgeted真实释放后退账，O(1)控制。
pub struct CheckedDirectedRenumberedGraph<'q,'a,'i,'l> {
    pub(super) request:&'q DirectedRenumberingRequest<'a,'i>,
    pub(super) candidate:BudgetedBuffer<'l,u64,Frozen>,
}
/// 同一已检块的共享准备，只借ledger；无读写、拆解或跨ledger出口。
/// 唯一owner字段沿Runtime真实释放payload/control后退账，不自定义Drop。
pub struct PreparedDirectedRenumberedGraph<'l> {
    pub(super) owner:PreparedResult<'l,u64>,
}
/// 独立于全部输入和ledger的完整只读结果；仅唯一finish成功后包装形成。
/// 不隐式Clone，无任意构造/裸地址/写入出口；最后Drop沿唯一SharedBuffer回收。
pub struct DirectedRenumberedGraphResult {
    pub(super) owner:SharedBuffer<u64>,
}
/// 每次从结果最终片建立独立Source/R身份；不保存借自身的Relation或属性视图。
/// candidate片寿命来自结果，Source借片不借candidate地址，故无自引用。
/// 原生借用保活结果；同Kind跨Reader运行期拒绝。构造O(m)，单次读取O(1)。
pub struct DirectedRenumberedGraphReader<'r> {
    pub(super) candidate:DirectedRenumberedGraphCandidateView<'r>,
    pub(super) source:DirectedGraphSource<'r>,
    pub(super) originals:Domain<OriginalSourceKind>,
}
