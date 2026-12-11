use cosmos_foundation::Result;
use cosmos_graph_schema::{VertexKind,OriginalSourceKind,VertexOriginsView};
use cosmos_index::{Domain,PermutationView};use cosmos_memory::LoanBuffer;
use crate::checked::add64;
/// 一个出现单位：原始typed位置经同R解析，编号不套实体q；末项最多两append。
/// 目标append成功即更新occurrence/emitted；末offset失败不回滚已写目标，
/// row不完成、active保留且occurrence=length，只能Err退出。offset成功才
/// 关闭行。前件active且slot<width；精确整数O(1)/无申请，无中途取消轮询。
pub(super) fn emit(domain:&Domain<VertexKind>,map:&PermutationView<'_,'_,'_,'_,VertexKind>,old:&VertexOriginsView<'_,'_,'_,'_>,originals:&Domain<OriginalSourceKind>,row:&mut u64,occurrence:&mut u64,length:&mut u64,emitted:&mut u64,active:&mut bool,offsets:&mut LoanBuffer<'_,u64>,targets:&mut LoanBuffer<'_,u64>)->Result<()>{
 let index=*row;let slot=*occurrence;let width=*length;let total=*emitted;
 let positioned=domain.position(index);let new=positioned?;let mapped=map.to_old(new);let previous=mapped?;
 let targeted=old.target_at(previous,slot);let original=targeted?;let mut numeric=originals.resolve(original);let value=numeric?;
 numeric=add64(slot,1);let next_slot=numeric?;numeric=add64(total,1);let next_total=numeric?;let last=next_slot==width;
 let mut operation=targets.append(value);operation?;*occurrence=next_slot;*emitted=next_total;
 if last{operation=offsets.append(next_total);operation?;*row=index+1;*occurrence=0;*length=0;*active=false;}
 Ok(())
}
