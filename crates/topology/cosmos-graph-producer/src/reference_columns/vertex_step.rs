use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_graph_schema::{VertexKind,EdgeKind,PartialVertexEdgeReferenceView};
use cosmos_index::{Domain,PermutationView};use cosmos_memory::LoanBuffer;
/// 已经公开完整预检；入口先取消，再核游标及两个前缀均等于at。
/// 最多256实体，两次emit append均成功才推进，失败不回滚/不续算。
/// O(256)/O(1)，精确整数，无分配/回调/共享写；空步观察，无尾轮询。
pub(super) fn step(new_v:&Domain<VertexKind>,new_e:&Domain<EdgeKind>,vertices:&PermutationView<'_,'_,'_,'_,VertexKind>,edges:&PermutationView<'_,'_,'_,'_,EdgeKind>,old:&PartialVertexEdgeReferenceView<'_,'_,'_,'_>,count:usize,next:&mut usize,present:&mut LoanBuffer<'_,u8>,targets:&mut LoanBuffer<'_,u64>,cancel:CancellationToken<'_>)->Result<bool>{
    let mut operation=crate::checked::observe(cancel);operation?;
    let mut at=*next;let mut invalid=at>count;if invalid{return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let mut actual=present.len();invalid=actual!=at;if invalid{return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    actual=targets.len();invalid=actual!=at;if invalid{return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let remaining=count-at;let long_chunk=remaining>256;let chunk=if long_chunk{256}else{remaining};let end=at+chunk;let mut active=at<end;
    while active{operation=super::vertex_emit::emit(new_v,new_e,vertices,edges,old,at,present,targets);operation?;at+=1;*next=at;active=at<end;}
    let complete=at==count;Ok(complete)
}
