use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_graph_schema::{VertexKind,OriginalSourceKind,VertexOriginsView};
use cosmos_index::{Domain,PermutationView};
use crate::common::observe;
/// 只读独立步骤先取消和游标检查，至多256个head/item，完整单位后才推进。
/// 正常active要求slot<width且row<count；越界IIV，完成不再尾轮询。
/// O(256)/O(1)，精确整数、无申请/共享写；失败不签发保持资格。
pub(super) fn step(domain:&Domain<VertexKind>,map:&PermutationView<'_,'_,'_,'_,VertexKind>,old:&VertexOriginsView<'_,'_,'_,'_>,new:&VertexOriginsView<'_,'_,'_,'_>,originals:&Domain<OriginalSourceKind>,count:u64,row:&mut u64,occurrence:&mut u64,length:&mut u64,active:&mut bool,cancel:CancellationToken<'_>)->Result<bool>{
 let mut operation=observe(cancel);operation?;
 let at=*row;let slot=*occurrence;let width=*length;let is_active=*active;
 let invalid=at>count || (!is_active && (slot!=0 || width!=0)) || (is_active && (at>=count || width==0 || slot>=width));
 if invalid{return Err(Error::new(ErrorCode::InternalInvariantViolation));}
 let mut units=0usize;let mut more=*row<count && units<256;
 while more{if *active{operation=super::vertex_item::item(domain,map,old,new,originals,row,occurrence,length,active);}else{operation=super::vertex_head::head(domain,map,old,new,row,length,active);}operation?;units+=1;more=*row<count && units<256;}
 let complete=*row==count;Ok(complete)
}
