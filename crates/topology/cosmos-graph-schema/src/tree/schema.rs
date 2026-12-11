use cosmos_index::U64KeySource;
use cosmos_memory::BufferLayout;

mod layout;
mod view;
mod read;

/// 源出现数所确定的无头两列请求；唯一 right_start 与 allocation 定义形状。
///
/// n=0 时无节点，否则 N=n+(n−1)，两列各 N 个精确 u64。没有树内容、
/// 存储拥有或认证事实；复制本请求不取得载荷或资源准入。
#[derive(Clone, Copy)]
pub struct SourceTreeLayout {
    right_start: usize,
    allocation: BufferLayout<u64>,
}

/// 同时借用真实 Source 与已初始化两列的未认证候选。
///
/// 建立时只核长度并按当前 Source 解释，不证明历史生产来源或任何树性质。
/// 活借用期间 Source 不可移动/替换，输入与 packed 不可修改；无可写出口、
/// Clone/Copy/Default 或独立拥有。无共享可变状态，线程能力沿真实借用类型。
pub struct SourceTreeCandidateView<'s, 'i, 'p, K> {
    source: &'s U64KeySource<'i, K>,
    layout: SourceTreeLayout,
    packed: &'p [u64],
}
