use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_graph_schema::{VertexKind,VertexU64PropertyView,PartialVertexU64PropertyView};
use cosmos_index::{Domain,PermutationView};
use crate::common::observe;

/// 真实旧序保持步骤，输入已绑定并满足count为真实旧域长；先取消/游标界。
/// 单实体full及partial均通过才推进，错误保留当前next；O(≤256)时间、
/// O(1)控制，空也观察、末无尾观察；0≤at≤end≤count保证精确增量无溢出。
/// 不申请或修改输入，所有引用保活，无并发写或Producer共享完成状态。
pub(super) fn step(domain:&Domain<VertexKind>,map:&PermutationView<'_,'_,'_,'_,VertexKind>,
    old_full:&VertexU64PropertyView<'_,'_,'_>,new_full:&VertexU64PropertyView<'_,'_,'_>,
    old_partial:&PartialVertexU64PropertyView<'_,'_,'_,'_>,new_partial:&PartialVertexU64PropertyView<'_,'_,'_,'_>,
    count:u64,next:&mut u64,cancel:CancellationToken<'_>)->Result<bool>{
    let mut operation=observe(cancel);operation?;
    let mut at=*next;let invalid=at>count;
    if invalid{return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let remaining=count-at;let long_chunk=remaining>256;let chunk=if long_chunk{256}else{remaining};let end=at+chunk;
    let mut active=at<end;
    while active{operation=super::vertex_item::check_item(domain,map,old_full,new_full,old_partial,new_partial,at);operation?;at+=1;*next=at;active=at<end;}
    let complete=at==count;Ok(complete)
}