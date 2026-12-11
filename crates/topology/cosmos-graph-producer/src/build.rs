use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_graph_schema::{DirectedGraphSource, DirectedTopologyCsrLayout};
use cosmos_memory::LoanBuffer;
use crate::{access::write64, checked::observe, copy_count::copy_count_loop,
    prefix::prefix_loop, reverse::reverse_scatter_loop, restore::restore_loop};

/// 在预先取得的 u64 Loan 中构造稳定 CSR；成功只完成未认证 Building。
///
/// 来源由真实 Source 保持 V/E、两端点与输入顺序；output 与来源借用独立，
/// 调用期独占 Loan。先取消，再唯一布局及完整容量预检；预检失败保持旧
/// 前缀，开始初始化后失败/取消只保留真实中间状态，不交付完整图。
/// 成功保留所有孤立点、边出现、自环和平行边，各行边号严格按输入顺序。
/// 时间 O(n+m)、额外控制 O(1)，n 为顶点数、m 为边出现数；最终单块外无
/// 动态 scratch，不申请或扩容。整数受检且无几何近似；无回调或共享写入。
/// 长 step 至多256项并先观察取消，恢复完成后不追加迟到取消。
pub fn build_directed_topology_csr(
    source: &DirectedGraphSource<'_>, output: &mut LoanBuffer<'_,u64>, token: CancellationToken<'_>,
) -> Result<()> {
    let observed = observe(token);
    observed?;
    let vertices = source.vertex_domain();
    let edges = source.edge_domain();
    let n = vertices.len();
    let m = edges.len();
    let requested = DirectedTopologyCsrLayout::new(n,m);
    let layout = requested?;
    let needed = layout.element_count();
    let capacity = output.capacity();
    let invalid = capacity < needed;
    if invalid { return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)); }
    let mut operation = output.truncate(0);
    operation?;
    operation = output.fill_to(needed,0,token);
    operation?;
    let packed = output.as_mut_slice();
    let split = layout.split_initialized_mut(packed);
    let parts = split?;
    let (header,sources,targets,offsets,out_edges) = parts;
    operation = write64(header,0,n); operation?;
    operation = write64(header,1,m); operation?;
    operation = copy_count_loop(source,sources,targets,offsets,token); operation?;
    operation = prefix_loop(offsets,m,token); operation?;
    operation = reverse_scatter_loop(sources,offsets,out_edges,token); operation?;
    operation = restore_loop(offsets,m,token); operation?;
    Ok(())
}
