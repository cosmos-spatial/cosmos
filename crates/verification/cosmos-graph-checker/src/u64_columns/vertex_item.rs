use cosmos_foundation::{Error,ErrorCode,Result};
use cosmos_graph_schema::{VertexKind,VertexU64PropertyView,PartialVertexU64PropertyView};
use cosmos_index::{Domain,PermutationView};

/// 旧位置经真实to_new，两侧公开read核full与Option部分属性，O(1)。
/// 精确整数，任一不保持CandidateRejected，低层错误原传；无申请/回调/写，
/// 视图及映射原生保活，不复用Producer反向搬运或比较None的原始载荷。
pub(super) fn check_item(domain:&Domain<VertexKind>,map:&PermutationView<'_,'_,'_,'_,VertexKind>,
    old_full:&VertexU64PropertyView<'_,'_,'_>,new_full:&VertexU64PropertyView<'_,'_,'_>,
    old_partial:&PartialVertexU64PropertyView<'_,'_,'_,'_>,new_partial:&PartialVertexU64PropertyView<'_,'_,'_,'_>,index:u64)->Result<()>{
    let positioned=domain.position(index);let old_position=positioned?;
    let mapped=map.to_new(old_position);let new_position=mapped?;
    let old_read=old_full.read(old_position);let old_value=old_read?;
    let new_read=new_full.read(new_position);let new_value=new_read?;
    let different=old_value!=new_value;if different{return Err(Error::new(ErrorCode::CandidateRejected));}
    let old_read_partial=old_partial.read(old_position);let old_partial_value=old_read_partial?;
    let new_read_partial=new_partial.read(new_position);let new_partial_value=new_read_partial?;
    let compared=super::compare_partial::compare_partial(old_partial_value,new_partial_value);compared
}