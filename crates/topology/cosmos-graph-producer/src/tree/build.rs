use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_graph_schema::SourceTreeLayout;
use cosmos_index::U64KeySource;
use cosmos_memory::LoanBuffer;
use crate::checked;
use super::emit_loop::emit_loop;

/// 按实际来源数量构造严格二叉源树的完整两列，成功仅完成未认证 Building。
///
/// 来源借用与独占 Loan 在调用期间有效，K 沿用 Sized，无其他 trait 要求。
/// 入口先观察取消，再规划布局和核完整容量；这三项拒绝均保留旧前缀。
/// 之后从 truncate(0) 开始重建，取消或失败允许留下私有精确初始化前缀，
/// 不返回完整候选。每步最多256个字，空树也进入一次步进取消观察；最后
/// 一步完成后直接成功，不追加迟到取消。后继检查和提交另行裁决。
///
/// n=0为空；非空 N=2n−1，分支按0起始堆编号，叶源覆盖每个出现，重复键
/// 不合并。不承诺叶的深度遍历保持输入顺序或几何邻近。u64精确写入，
/// 不读取键值；时间 O(n)、额外控制 O(1)、新增动态工作区0，已有输出需2N字。
/// 无递归、unsafe、回调或共享写状态；不封存、认证或发布。
pub fn build_source_tree<K>(
    source: &U64KeySource<'_, K>,
    output: &mut LoanBuffer<'_, u64>,
    token: CancellationToken<'_>,
) -> Result<()> {
    let mut operation = checked::observe(token);
    operation?;
    let n = source.len();
    let requested = SourceTreeLayout::new(n);
    let layout = requested?;
    let nodes = layout.node_count();
    let needed = layout.element_count();
    let capacity = output.capacity();
    let invalid = capacity < needed;
    if invalid { return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)); }
    operation = output.truncate(0);
    operation?;
    operation = emit_loop(nodes, needed, output, token);
    operation?;
    Ok(())
}
