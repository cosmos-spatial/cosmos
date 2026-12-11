use super::CheckedSourceTree;

mod node_kind;
mod position;
mod read;
mod checked;
mod cost;
pub use node_kind::SourceTreeNodeKind;
pub use cost::source_tree_read_control_cost;

/// 当前活跃实际 Checked 对象的局部节点位置，不是原始 Source 位置。
///
/// 私有借用阻止原对象在后续使用位置前移动/释放；相同 Source、载荷或
/// 下标不赋予另一树的读取权。位置可复制，不要求 K 可复制或为静态寿命。
/// index 仅是局部整数；不承诺跨对象移动/重建的持久身份，无独立认证资格。
/// O(1) 持有空间，无申请、重绑、默认构造或共享可写状态。
pub struct SourceTreeNodePosition<'t, 's, 'i, 'l, K> {
    tree: &'t CheckedSourceTree<'s, 'i, 'l, K>,
    index: usize,
}

#[cfg(test)]
mod contract;
