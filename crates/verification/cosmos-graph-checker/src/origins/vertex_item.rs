use cosmos_foundation::{Error,ErrorCode,Result};
use cosmos_graph_schema::{VertexKind,OriginalSourceKind,VertexOriginsView};
use cosmos_index::{Domain,PermutationView};
/// 独立读取旧/新同次出现，各经同R.resolve后精确比编号，R不套实体q。
/// 前件active且slot<width；不同CandidateRejected，设施错原样；只有比较
/// 成功才推进/关行。O(1)/O(1)，无申请/输入写/回调，不消费Producer状态。
pub(super) fn item(domain:&Domain<VertexKind>,map:&PermutationView<'_,'_,'_,'_,VertexKind>,old:&VertexOriginsView<'_,'_,'_,'_>,new:&VertexOriginsView<'_,'_,'_,'_>,originals:&Domain<OriginalSourceKind>,row:&mut u64,occurrence:&mut u64,length:&mut u64,active:&mut bool)->Result<()>{
 let index=*row;let slot=*occurrence;let width=*length;
 let positioned=domain.position(index);let previous=positioned?;let mapped=map.to_new(previous);let current=mapped?;
 let mut targeted=old.target_at(previous,slot);let old_target=targeted?;targeted=new.target_at(current,slot);let new_target=targeted?;
 let mut numeric=originals.resolve(old_target);let old_index=numeric?;numeric=originals.resolve(new_target);let new_index=numeric?;
 let mut different=old_index!=new_index;if different{return Err(Error::new(ErrorCode::CandidateRejected));}
 // slot<width<=u64::MAX，故slot+1可表示；row在真实域内，关行增量同样不溢出。
 let next_slot=slot+1;different=next_slot==width;
 if different{*row=index+1;*occurrence=0;*length=0;*active=false;}else{*occurrence=next_slot;}Ok(())
}
