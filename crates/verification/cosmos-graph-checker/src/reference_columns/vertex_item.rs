use cosmos_foundation::{Error,ErrorCode,Result};use cosmos_graph_schema::{VertexKind,EdgeKind,PartialVertexEdgeReferenceView};use cosmos_index::{Domain,PermutationView};
/// 独立旧V→qV新载体，嵌套匹配Option；Some旧目标经qE后与实际目标分别
/// 在真实新E resolve再比数字，None不读/比较载荷。O(1)，精确整数，
/// 无分配/写入/轮询/回调；错保持CandidateRejected，设施错原样传播。
pub(super) fn item(old_v:&Domain<VertexKind>,new_e:&Domain<EdgeKind>,vertices:&PermutationView<'_,'_,'_,'_,VertexKind>,edges:&PermutationView<'_,'_,'_,'_,EdgeKind>,old:&PartialVertexEdgeReferenceView<'_,'_,'_,'_>,new:&PartialVertexEdgeReferenceView<'_,'_,'_,'_>,index:u64)->Result<()>{
    let positioned=old_v.position(index);let old_carrier=positioned?;let mapped=vertices.to_new(old_carrier);let new_carrier=mapped?;
    let old_read=old.read(old_carrier);let old_value=old_read?;let new_read=new.read(new_carrier);let new_value=new_read?;
    match old_value{
        None=>match new_value{None=>Ok(()),Some(_)=>Err(Error::new(ErrorCode::CandidateRejected))},
        Some(old_target)=>match new_value{None=>Err(Error::new(ErrorCode::CandidateRejected)),Some(actual)=>{
            let mapped=edges.to_new(old_target);let expected=mapped?;
            let mut resolved=new_e.resolve(expected);let expected_index=resolved?;resolved=new_e.resolve(actual);let actual_index=resolved?;
            let different=expected_index!=actual_index;if different{Err(Error::new(ErrorCode::CandidateRejected))}else{Ok(())}
        }}
    }
}
