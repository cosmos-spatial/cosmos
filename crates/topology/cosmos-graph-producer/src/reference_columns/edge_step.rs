use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_graph_schema::{VertexKind,EdgeKind,EdgeVertexReferenceView};
use cosmos_index::{Domain,PermutationView};use cosmos_memory::LoanBuffer;
/// 先取消，再核游标/前缀；每步最多256完整边引用，成功才推进。
/// O(256)/O(1)，精确整数，无申请/回调/共享写；空步观察，无尾轮询。
pub(super) fn step(new_e:&Domain<EdgeKind>,new_v:&Domain<VertexKind>,edges:&PermutationView<'_,'_,'_,'_,EdgeKind>,vertices:&PermutationView<'_,'_,'_,'_,VertexKind>,old:&EdgeVertexReferenceView<'_,'_,'_>,count:usize,next:&mut usize,targets:&mut LoanBuffer<'_,u64>,cancel:CancellationToken<'_>)->Result<bool>{
    let mut operation=crate::checked::observe(cancel);operation?;
    let mut at=*next;let mut invalid=at>count;if invalid{return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let actual=targets.len();invalid=actual!=at;if invalid{return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let remaining=count-at;let long_chunk=remaining>256;let chunk=if long_chunk{256}else{remaining};let end=at+chunk;let mut active=at<end;
    while active{operation=super::edge_emit::emit(new_e,new_v,edges,vertices,old,at,targets);operation?;at+=1;*next=at;active=at<end;}
    let complete=at==count;Ok(complete)
}
