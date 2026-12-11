use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_graph_schema::{DirectedGraphSource,VertexKind,EdgeKind};
use cosmos_index::{Domain,PermutationView};
use cosmos_memory::LoanBuffer;
use crate::checked::{observe,to_usize};
use super::step::step;

/// 按新边 j 生成 qV(s(pE(j)))、qV(t(pE(j))) 两条完整原始端点列。
///
/// old 为完整 Source；两 map 必须真实绑定其旧域及给出的目标双域，
/// 空域与同域自同构同样核验。入口取消、身份、长度换算、两容量及再次
/// 取消全部成功后才截短两旧前缀；预检失败保持原值。开始后失败只保留
/// 真实初始化前缀，不交付 Source 或认证。每边两端先完整取得，再依次
/// append source/target；次 append 失败不回滚或续算，重试完整入口。
/// 精确 u64，无舍入；孤立点由双射域保留，自环/平行边/全部边均保留。
/// 时间 O(m)、控制空间 O(1)，m 为边数；每步至多256边，空步仍取消，
/// 末步无尾观察。不申请、不发布、无 unsafe/回调/共享写；所有输入、
/// map、域和两条独占 Loan 在调用期间保活，不允许冲突修改。
pub fn build_directed_renumbered_endpoints(
    old:&DirectedGraphSource<'_>,new_vertices:&Domain<VertexKind>,new_edges:&Domain<EdgeKind>,
    vertex_map:&PermutationView<'_,'_,'_,'_,VertexKind>,edge_map:&PermutationView<'_,'_,'_,'_,EdgeKind>,
    sources:&mut LoanBuffer<'_,u64>,targets:&mut LoanBuffer<'_,u64>,cancel:CancellationToken<'_>,
)->Result<()> {
    let mut operation=observe(cancel);operation?;
    let old_vertices=old.vertex_domain();let old_edges=old.edge_domain();
    operation=vertex_map.check_domains(old_vertices,new_vertices);operation?;
    operation=edge_map.check_domains(old_edges,new_edges);operation?;
    let count64=new_edges.len();let converted=to_usize(count64);let count=converted?;
    let mut capacity=sources.capacity();let mut invalid=capacity<count;
    if invalid{return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));}
    capacity=targets.capacity();invalid=capacity<count;
    if invalid{return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));}
    operation=observe(cancel);operation?;
    operation=sources.truncate(0);operation?;operation=targets.truncate(0);operation?;
    let mut next=0;
    loop {
        let next_ref=&mut next;
        let stepped=step(old,new_vertices,new_edges,vertex_map,edge_map,count,next_ref,sources,targets,cancel);
        let complete=stepped?;if complete{return Ok(());}
    }
}
