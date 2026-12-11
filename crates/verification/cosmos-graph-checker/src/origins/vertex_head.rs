use cosmos_foundation::{Error,ErrorCode,Result};
use cosmos_graph_schema::{VertexKind,VertexOriginsView};
use cosmos_index::{Domain,PermutationView};
/// 按旧实体经q定位新行，两完整行长须相等；空行也消耗一个单位。
/// 前件inactive且row在域内，长度不同CandidateRejected，其余原样；
/// O(1)/O(1)，无申请/共享写，保持输入，成功才推进或打开非空行。
pub(super) fn head(domain:&Domain<VertexKind>,map:&PermutationView<'_,'_,'_,'_,VertexKind>,old:&VertexOriginsView<'_,'_,'_,'_>,new:&VertexOriginsView<'_,'_,'_,'_>,row:&mut u64,length:&mut u64,active:&mut bool)->Result<()>{
 let index=*row;let positioned=domain.position(index);let previous=positioned?;let mapped=map.to_new(previous);let current=mapped?;
 let mut numeric=old.target_count(previous);let old_count=numeric?;numeric=new.target_count(current);let new_count=numeric?;
 let different=old_count!=new_count;if different{return Err(Error::new(ErrorCode::CandidateRejected));}
 if old_count==0{*row=index+1;}else{*length=old_count;*active=true;}Ok(())
}
