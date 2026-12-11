use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_graph_schema::{DirectedGraphSource,VertexKind,EdgeKind,VertexU64PropertyView,PartialVertexU64PropertyView,EdgeU64PropertyView,PartialEdgeU64PropertyView};
use cosmos_index::PermutationView;
use cosmos_memory::LoanBuffer;
use crate::checked::{observe,to_usize};

/// 在两个最终Source及真实双射上按新序构造四类旁列，六输出全部预检后才写。
///
/// 输入四旧view必须借旧Source，map须绑定实际两端；空域同样核身份。任意
/// 合法初始化前缀允许，预取消/绑定/形状容量失败保持六前缀和值；开始后
/// 错误只保留私有准确初始化前缀，完整入口重试，不允许续用半成品。
/// Some(v)写1/v、None写0/0，全部值槽实际初始化，0不是缺省哨兵。成功
/// 每列长度为对应新域长，输入/map不写。精确整数，O(n+m)时间/O(1)控制，
/// 外借4u64及2u8列容量分别n/m；每步≤256实体，无申请/unsafe/回调/并发写。
/// 原生借用保活两Source/八输入载荷/p/q，调用方保活输出；不签检查或发布。
pub fn build_directed_u64_columns(
    old_source:&DirectedGraphSource<'_>,new_source:&DirectedGraphSource<'_>,
    vertex_map:&PermutationView<'_,'_,'_,'_,VertexKind>,edge_map:&PermutationView<'_,'_,'_,'_,EdgeKind>,
    old_vertex_full:&VertexU64PropertyView<'_,'_,'_>,old_vertex_partial:&PartialVertexU64PropertyView<'_,'_,'_,'_>,
    old_edge_full:&EdgeU64PropertyView<'_,'_,'_>,old_edge_partial:&PartialEdgeU64PropertyView<'_,'_,'_,'_>,
    vertex_full_output:&mut LoanBuffer<'_,u64>,vertex_present_output:&mut LoanBuffer<'_,u8>,vertex_partial_output:&mut LoanBuffer<'_,u64>,
    edge_full_output:&mut LoanBuffer<'_,u64>,edge_present_output:&mut LoanBuffer<'_,u8>,edge_partial_output:&mut LoanBuffer<'_,u64>,cancel:CancellationToken<'_>,
)->Result<()> {
    let mut operation=observe(cancel); operation?;
    let old_v=old_source.vertex_domain(); let new_v=new_source.vertex_domain();
    let old_e=old_source.edge_domain(); let new_e=new_source.edge_domain();
    operation=vertex_map.check_domains(old_v,new_v); operation?;
    operation=edge_map.check_domains(old_e,new_e); operation?;
    operation=old_vertex_full.check_source(old_source); operation?;
    operation=old_vertex_partial.check_source(old_source); operation?;
    operation=old_edge_full.check_source(old_source); operation?;
    operation=old_edge_partial.check_source(old_source); operation?;
    let n64=new_v.len(); let m64=new_e.len();
    let mut converted=to_usize(n64); let n=converted?;
    converted=to_usize(m64); let m=converted?;
    let mut capacity=vertex_full_output.capacity(); let mut invalid=capacity<n;
    if invalid {return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));}
    capacity=vertex_present_output.capacity(); invalid=capacity<n;
    if invalid {return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));}
    capacity=vertex_partial_output.capacity(); invalid=capacity<n;
    if invalid {return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));}
    capacity=edge_full_output.capacity(); invalid=capacity<m;
    if invalid {return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));}
    capacity=edge_present_output.capacity(); invalid=capacity<m;
    if invalid {return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));}
    capacity=edge_partial_output.capacity(); invalid=capacity<m;
    if invalid {return Err(Error::new(ErrorCode::RepresentationCapacityExceeded));}
    operation=observe(cancel); operation?;
    operation=vertex_full_output.truncate(0); operation?;
    operation=vertex_present_output.truncate(0); operation?;
    operation=vertex_partial_output.truncate(0); operation?;
    operation=edge_full_output.truncate(0); operation?;
    operation=edge_present_output.truncate(0); operation?;
    operation=edge_partial_output.truncate(0); operation?;
    let mut next=0usize; let next_ref=&mut next;
    let mut stepped;
    let mut complete;
    loop {
        stepped=super::vertex_step::step(new_v,vertex_map,old_vertex_full,old_vertex_partial,n,next_ref,vertex_full_output,vertex_present_output,vertex_partial_output,cancel);
        complete=stepped?; if complete {break;}
    }
    *next_ref=0;
    loop {
        stepped=super::edge_step::step(new_e,edge_map,old_edge_full,old_edge_partial,m,next_ref,edge_full_output,edge_present_output,edge_partial_output,cancel);
        complete=stepped?; if complete {break;}
    }
    Ok(())
}