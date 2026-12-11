use cosmos_foundation::{Error,ErrorCode,Result,checked::checked_add};
use cosmos_index::relation_control_cost;
use crate::{VertexKind,EdgeKind,OriginalSourceKind,directed_topology_schema_control_cost};
/// 固定来源Schema完整控制费AS+max(G,RV,RE)，单位字节，十三父全加。
/// 每条子链先成功；未知/溢出拒为表示容量错误，运行O(1)，无申请或共享写。
/// 输入、动态owner、宿主与机器栈另核，不认证业务来源历史。
pub fn directed_origins_schema_control_cost()->Result<u64>{
    let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut numeric=directed_topology_schema_control_cost();let mut child=numeric?;
    numeric=relation_control_cost::<VertexKind,OriginalSourceKind>();let mut candidate=numeric?;let mut larger=candidate>child;if larger{child=candidate;}
    numeric=relation_control_cost::<EdgeKind,OriginalSourceKind>();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    let mut checked=const{super::parent::complete_parent()};numeric=checked.ok_or(size_error);let parent=numeric?;
    checked=checked_add(parent,child);numeric=checked.ok_or(size_error);numeric
}
