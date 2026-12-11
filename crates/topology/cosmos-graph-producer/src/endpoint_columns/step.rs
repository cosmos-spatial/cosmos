use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_graph_schema::{DirectedGraphSource,VertexKind,EdgeKind};
use cosmos_index::{Domain,PermutationView};
use cosmos_memory::LoanBuffer;
use crate::checked::observe;
use super::item::item;

/// 同一真实构造步：先取消，再核 next<=count 及两前缀恰等 next。
/// 前件为入口已核四端、两容量及 count 为目标边数；每次至多256边，
/// 两 append 都成功后才推进 next。次 append 失败时(i+1,i,i)仅可退出，
/// 再直接调用由前缀不等返回IIV。空步仍取消，末步无尾观察；精确整数，
/// 时间 O(min(256,count-next))、空间 O(1)，无申请/回调/并发写。
pub(super) fn step(old:&DirectedGraphSource<'_>,new_vertices:&Domain<VertexKind>,new_edges:&Domain<EdgeKind>,
    vertex_map:&PermutationView<'_,'_,'_,'_,VertexKind>,edge_map:&PermutationView<'_,'_,'_,'_,EdgeKind>,
    count:usize,next:&mut usize,sources:&mut LoanBuffer<'_,u64>,targets:&mut LoanBuffer<'_,u64>,cancel:CancellationToken<'_>,
)->Result<bool>{
    let mut operation=observe(cancel);operation?;
    let mut at=*next;let mut invalid=at>count;
    if invalid{return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let mut actual=sources.len();invalid=actual!=at;
    if invalid{return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    actual=targets.len();invalid=actual!=at;
    if invalid{return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let remaining=count-at;let long_chunk=remaining>256;let chunk=if long_chunk{256}else{remaining};
    let end=at+chunk;let mut active=at<end;
    while active {
        operation=item(old,new_vertices,new_edges,vertex_map,edge_map,sources,targets,at);operation?;
        at+=1;*next=at;active=at<end;
    }
    let complete=at==count;Ok(complete)
}
