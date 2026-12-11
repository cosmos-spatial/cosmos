use cosmos_foundation::Result;
use cosmos_graph_schema::{VertexKind,VertexOriginsView};
use cosmos_index::{Domain,PermutationView};use cosmos_memory::LoanBuffer;
/// 一个行头单位：新位置经p取旧行长；空行也提交一个offset。
/// 非空只打开行；append成功后才推进空行。前件row在真实域内且inactive，
/// occurrence/length为0。O(1)/无申请、精确整数，失败保持已完成真实前缀。
pub(super) fn head(domain:&Domain<VertexKind>,map:&PermutationView<'_,'_,'_,'_,VertexKind>,old:&VertexOriginsView<'_,'_,'_,'_>,emitted:u64,row:&mut u64,length:&mut u64,active:&mut bool,offsets:&mut LoanBuffer<'_,u64>)->Result<()>{
 let index=*row;let positioned=domain.position(index);let new=positioned?;let mapped=map.to_old(new);let previous=mapped?;
 let numeric=old.target_count(previous);let width=numeric?;let empty=width==0;
 if empty{let operation=offsets.append(emitted);operation?;*row=index+1;}else{*length=width;*active=true;}
 Ok(())
}
