use cosmos_foundation::Result;use cosmos_graph_schema::{VertexKind,EdgeKind,PartialVertexEdgeReferenceView};
use cosmos_index::{Domain,PermutationView};use cosmos_memory::LoanBuffer;
/// 新V经pV取得旧载体；Some目标经qE并在真实新E resolve，None写0/0。
/// 标记先append，值后append；第二次失败不得伪造原子回滚或推进游标。
/// O(1)，精确整数，无申请/轮询/回调/共享写，完整借用保持到返回。
pub(super) fn emit(new_v:&Domain<VertexKind>,new_e:&Domain<EdgeKind>,vertices:&PermutationView<'_,'_,'_,'_,VertexKind>,edges:&PermutationView<'_,'_,'_,'_,EdgeKind>,old:&PartialVertexEdgeReferenceView<'_,'_,'_,'_>,index:usize,present:&mut LoanBuffer<'_,u8>,targets:&mut LoanBuffer<'_,u64>)->Result<()>{
    let converted=crate::checked::to_u64(index);let index64=converted?;
    let positioned=new_v.position(index64);let new_carrier=positioned?;let mapped=vertices.to_old(new_carrier);let old_carrier=mapped?;
    let read=old.read(old_carrier);let value=read?;let marker;let payload;
    match value{None=>{marker=0;payload=0;},Some(old_target)=>{let mapped=edges.to_new(old_target);let new_target=mapped?;let resolved=new_e.resolve(new_target);payload=resolved?;marker=1;}}
    let written=present.append(marker);written?;targets.append(payload)
}
