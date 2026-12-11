use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_graph_schema::{VertexKind,OriginalSourceKind,VertexOriginsView};
use cosmos_index::{Domain,PermutationView};use cosmos_memory::LoanBuffer;
use crate::checked::{observe,add64,to_usize};
/// 真实有界步骤：先取消及状态/两前缀核验，每段至多256个行头或出现。
/// 正常active必有occurrence<length；末offset失败留下occurrence=length的
/// 仅错误退出态，下次无取消调用必须IIV，禁止续跑。完成时emitted=total。
/// O(256)/O(1)，精确整数、无申请或共享写；空步也观察，末单位后无尾轮询。
pub(super) fn step(domain:&Domain<VertexKind>,map:&PermutationView<'_,'_,'_,'_,VertexKind>,old:&VertexOriginsView<'_,'_,'_,'_>,originals:&Domain<OriginalSourceKind>,
 count:u64,total:u64,row:&mut u64,occurrence:&mut u64,length:&mut u64,emitted:&mut u64,active:&mut bool,offsets:&mut LoanBuffer<'_,u64>,targets:&mut LoanBuffer<'_,u64>,cancel:CancellationToken<'_>)->Result<bool>{
 let mut operation=observe(cancel);operation?;
 let at=*row;let slot=*occurrence;let width=*length;let written=*emitted;let is_active=*active;
 let mut invalid=at>count || written>total || written<slot || (!is_active && (slot!=0 || width!=0)) || (is_active && (at>=count || width==0 || slot>=width || written>=total));
 if invalid{return Err(Error::new(ErrorCode::InternalInvariantViolation));}
 let numeric=add64(at,1);let expected_offset64=numeric?;let mut converted=to_usize(expected_offset64);let expected_offsets=converted?;
 converted=to_usize(written);let expected_targets=converted?;
 let mut actual=offsets.len();invalid=actual!=expected_offsets;if invalid{return Err(Error::new(ErrorCode::InternalInvariantViolation));}
 actual=targets.len();invalid=actual!=expected_targets;if invalid{return Err(Error::new(ErrorCode::InternalInvariantViolation));}
 let mut units=0usize;let mut more=*row<count && units<256;
 while more{
  if *active{operation=super::vertex_emit::emit(domain,map,old,originals,row,occurrence,length,emitted,active,offsets,targets);}
  else{operation=super::vertex_head::head(domain,map,old,*emitted,row,length,active,offsets);}
  operation?;units+=1;more=*row<count && units<256;
 }
 let complete=*row==count;
 if complete && *emitted!=total{return Err(Error::new(ErrorCode::InternalInvariantViolation));}
 Ok(complete)
}
