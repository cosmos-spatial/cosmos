use cosmos_foundation::{Error,ErrorCode,Result};use cosmos_graph_schema::{VertexKind,EdgeKind,EdgeVertexReferenceView};use cosmos_index::{Domain,PermutationView};
/// 独立旧E→qE新载体，旧引用经qV得预期；两目标分别真实新V resolve。
/// O(1)，精确整数，无分配/写入/轮询/回调，失败原样传播，无Producer。
pub(super) fn item(old_e:&Domain<EdgeKind>,new_v:&Domain<VertexKind>,edges:&PermutationView<'_,'_,'_,'_,EdgeKind>,vertices:&PermutationView<'_,'_,'_,'_,VertexKind>,old:&EdgeVertexReferenceView<'_,'_,'_>,new:&EdgeVertexReferenceView<'_,'_,'_>,index:u64)->Result<()>{
    let positioned=old_e.position(index);let old_carrier=positioned?;let mapped=edges.to_new(old_carrier);let new_carrier=mapped?;
    let old_read=old.read(old_carrier);let old_target=old_read?;let new_read=new.read(new_carrier);let actual=new_read?;
    let mapped=vertices.to_new(old_target);let expected=mapped?;
    let mut resolved=new_v.resolve(expected);let expected_index=resolved?;resolved=new_v.resolve(actual);let actual_index=resolved?;
    let different=expected_index!=actual_index;if different{Err(Error::new(ErrorCode::CandidateRejected))}else{Ok(())}
}
