use cosmos_foundation::Result;use cosmos_graph_schema::{VertexKind,EdgeKind,EdgeVertexReferenceView};
use cosmos_index::{Domain,PermutationView};use cosmos_memory::LoanBuffer;
/// 新E经pE取得旧载体，再qV转换旧引用目标，在真实新V resolve后写入。
/// O(1)，精确整数，无申请/轮询/回调/共享写；失败原样传播，不推进实体。
pub(super) fn emit(new_e:&Domain<EdgeKind>,new_v:&Domain<VertexKind>,edges:&PermutationView<'_,'_,'_,'_,EdgeKind>,vertices:&PermutationView<'_,'_,'_,'_,VertexKind>,old:&EdgeVertexReferenceView<'_,'_,'_>,index:usize,targets:&mut LoanBuffer<'_,u64>)->Result<()>{
    let converted=crate::checked::to_u64(index);let index64=converted?;
    let positioned=new_e.position(index64);let new_carrier=positioned?;let mapped=edges.to_old(new_carrier);let old_carrier=mapped?;
    let read=old.read(old_carrier);let old_target=read?;let mapped=vertices.to_new(old_target);let new_target=mapped?;
    let resolved=new_v.resolve(new_target);let payload=resolved?;targets.append(payload)
}
