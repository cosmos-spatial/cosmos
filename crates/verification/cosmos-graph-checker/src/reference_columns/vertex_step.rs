use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_graph_schema::{VertexKind,EdgeKind,PartialVertexEdgeReferenceView};use cosmos_index::{Domain,PermutationView};
/// 按旧V序每步核至多256项；入口先取消/游标，item完整成功才推进。
/// 无输出写入，O(256)/O(1)，精确整数，空步观察，末步无尾轮询。
pub(super) fn step(old_v:&Domain<VertexKind>,new_e:&Domain<EdgeKind>,vertices:&PermutationView<'_,'_,'_,'_,VertexKind>,edges:&PermutationView<'_,'_,'_,'_,EdgeKind>,old:&PartialVertexEdgeReferenceView<'_,'_,'_,'_>,new:&PartialVertexEdgeReferenceView<'_,'_,'_,'_>,count:u64,next:&mut u64,cancel:CancellationToken<'_>)->Result<bool>{
    let mut operation=crate::common::observe(cancel);operation?;let mut at=*next;let invalid=at>count;if invalid{return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let remaining=count-at;let long_chunk=remaining>256;let chunk=if long_chunk{256}else{remaining};let end=at+chunk;let mut active=at<end;
    while active{operation=super::vertex_item::item(old_v,new_e,vertices,edges,old,new,at);operation?;at+=1;*next=at;active=at<end;}
    let complete=at==count;Ok(complete)
}
