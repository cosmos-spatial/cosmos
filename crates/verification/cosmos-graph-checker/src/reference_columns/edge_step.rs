use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_graph_schema::{VertexKind,EdgeKind,EdgeVertexReferenceView};use cosmos_index::{Domain,PermutationView};
/// 按旧E序每步核至多256项；入口取消/游标，错误不推进。O(256)/O(1)，
/// 精确整数，无分配/写入/回调，空步观察且末步无尾轮询。
pub(super) fn step(old_e:&Domain<EdgeKind>,new_v:&Domain<VertexKind>,edges:&PermutationView<'_,'_,'_,'_,EdgeKind>,vertices:&PermutationView<'_,'_,'_,'_,VertexKind>,old:&EdgeVertexReferenceView<'_,'_,'_>,new:&EdgeVertexReferenceView<'_,'_,'_>,count:u64,next:&mut u64,cancel:CancellationToken<'_>)->Result<bool>{
    let mut operation=crate::common::observe(cancel);operation?;let mut at=*next;let invalid=at>count;if invalid{return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let remaining=count-at;let long_chunk=remaining>256;let chunk=if long_chunk{256}else{remaining};let end=at+chunk;let mut active=at<end;
    while active{operation=super::edge_item::item(old_e,new_v,edges,vertices,old,new,at);operation?;at+=1;*next=at;active=at<end;}
    let complete=at==count;Ok(complete)
}
