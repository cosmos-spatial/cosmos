//! 单块源树的未认证形状；键与两树列始终来自同一借用。
use cosmos_index::U64KeySource;
use cosmos_memory::BufferLayout;
mod layout;
mod decode;
mod view;
mod read;
mod cost;
pub use decode::decode_owned_source_tree;
pub use cost::owned_source_tree_schema_control_cost;

/// 唯一树起点及完整申请；头 n 仍是载荷内唯一数量权威。
/// 空源也保留一字头；本值不拥有载荷，不证明内容或资源准入。
#[derive(Clone, Copy)]
pub struct OwnedSourceTreeLayout {
    tree_start: usize,
    allocation: BufferLayout<u64>,
}

/// 同时借真实 Source 和同一完整初始化块的未认证候选。
/// 没有写、克隆、重绑或认证出口，活借用禁止移动/改写两个输入。
pub struct OwnedSourceTreeCandidateView<'s, 'i, 'p, K> {
    source: &'s U64KeySource<'i, K>,
    layout: OwnedSourceTreeLayout,
    packed: &'p [u64],
}
#[cfg(test)]
mod contract;

pub use cost::owned_source_tree_preflight_control_cost;
