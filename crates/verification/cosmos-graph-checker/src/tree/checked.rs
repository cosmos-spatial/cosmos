use cosmos_index::U64KeySource;
use cosmos_memory::Frozen;
use cosmos_runtime::BudgetedBuffer;

mod check;
mod verify;
mod marks;
mod scan;
mod branch;
mod leaf;
mod read;
mod arithmetic;
mod access;
mod owned;
pub use owned::{CheckedOwnedSourceTree, PreparedOwnedSourceTree, OwnedSourceTreeResult, OwnedSourceTreeReader, OwnedSourceTreeNodePosition, OwnedSourceTreeNodeKind, check_owned_source_tree, owned_source_tree_checker_control_cost, owned_source_tree_result_control_cost, owned_source_tree_read_control_cost};
pub use check::check_source_tree;
pub use access::{SourceTreeNodePosition, SourceTreeNodeKind, source_tree_read_control_cost};

/// 完整独立检查后绑定真实 Source 与同一 Frozen 的调用内拥有值。
///
/// right=0 唯一定义叶，其源号与 [0,n) 双射；分支两孩子不同且严格后向
/// 编号，每个非根恰一父，故根0可达全部节点且无环。空源对应空树。
/// 允许重复源值及任意合法树形，不依赖 Producer 排布。只有子模块的最后
/// handoff 能初次构造；无 Clone/Copy/Default、重绑、拆解或可写出口。
/// Source、输入及 ledger 的借用持续约束本值，移动保持同一资源责任；
/// 额外持有空间 O(1)，无申请或共享可写状态，不签发独立发布资格。
pub struct CheckedSourceTree<'s, 'i, 'l, K> {
    source: &'s U64KeySource<'i, K>,
    candidate: BudgetedBuffer<'l, u64, Frozen>,
}

pub use owned::owned_source_tree_query_planning_control_cost;
