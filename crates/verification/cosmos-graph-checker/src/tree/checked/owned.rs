//! 同一完整 Frozen 的联合签发、一次发布及独立只读结果。
use core::marker::PhantomData;
use cosmos_index::U64KeySource;
use cosmos_memory::{Frozen, SharedBuffer};
use cosmos_runtime::{BudgetedBuffer, PreparedResult};
mod check;
mod verify;
mod keys;
mod key_step;
mod prepare;
mod finish;
mod share;
mod reader;
mod cost;
pub use check::check_owned_source_tree;
pub use reader::OwnedSourceTreeNodeKind;
pub use cost::{owned_source_tree_checker_control_cost, owned_source_tree_result_control_cost, owned_source_tree_read_control_cost};

/// 完整逐键与全树检查后，继续绑定同一实际 Source、Frozen 和账目责任。
/// 无任意构造、重绑、拆解或可写出口；只有 check 后代能初次签发。
pub struct CheckedOwnedSourceTree<'s, 'i, 'l, K> {
    source: &'s U64KeySource<'i, K>,
    candidate: BudgetedBuffer<'l, u64, Frozen>,
}
/// 共享控制已备妥；仅借 ledger，完整 prepare 返回消费后脱离 Source。
pub struct PreparedOwnedSourceTree<'l, K> {
    owner: PreparedResult<'l, u64>,
    marker: PhantomData<fn(K) -> K>,
}
/// 唯一 Runtime 收口后的独立不可变结果；显式 try_clone，无默认/裸载荷工厂。
/// 不拥有 K 实体，K 保持不变；实际共享回收由既有 Memory 泛型链承担。
pub struct OwnedSourceTreeResult<K> {
    owner: SharedBuffer<u64>,
    marker: PhantomData<fn(K) -> K>,
}
/// 借结果自持键形成新真实 Source；tree 只借同块，不存自引用 View。
/// 活跃位置借本 Reader，不能混用同块的另一 Reader 或原输入域。
pub struct OwnedSourceTreeReader<'r, K> {
    source: U64KeySource<'r, K>,
    tree: &'r [u64],
}
/// 绑定实际 Reader 对象的局部节点位置；字段私有，范围由受检工厂保证。
pub struct OwnedSourceTreeNodePosition<'t, 'r, K> {
    reader: &'t OwnedSourceTreeReader<'r, K>,
    index: usize,
}

pub use cost::owned_source_tree_query_planning_control_cost;
