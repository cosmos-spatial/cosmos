use cosmos_foundation::{CancellationToken,Error};
use cosmos_graph_schema::DirectedRenumberingRequest;
use cosmos_memory::{Building,Frozen};
use cosmos_runtime::BudgetedBuffer;
use super::{CheckedDirectedRenumberedGraph,checked::observe};

/// 完整核同一Frozen全部23段及独立双射，成功才保留同Request的已检值。
/// 先入口取消再独立worker；失败完整交回原Frozen，无复制或重绑。scratch
/// 独立借用且无申请，成功返回不借scratch。O(n+m+LV+LE)时间/O(1)控制，
/// 每步≤256，空域仍核身份；精确整数，含孤立/自环/平行边，无unsafe/并发写。
/// 本资格不推导几何性质；最后交接另观察取消，不以局部成功冒完整认证。
pub fn check_directed_renumbered_graph<'q,'a,'i,'l>(
    request:&'q DirectedRenumberingRequest<'a,'i>,candidate:BudgetedBuffer<'l,u64,Frozen>,
    qv:&mut BudgetedBuffer<'_,u64,Building>,qe:&mut BudgetedBuffer<'_,u64,Building>,
    bitmap:&mut BudgetedBuffer<'_,u8,Building>,vertex_lane:&mut BudgetedBuffer<'_,u8,Building>,
    edge_lane:&mut BudgetedBuffer<'_,u8,Building>,cancel:CancellationToken<'_>,
)->core::result::Result<CheckedDirectedRenumberedGraph<'q,'a,'i,'l>,(Error,BudgetedBuffer<'l,u64,Frozen>)>{
    let observed=observe(cancel);
    if let Err(error)=observed{let failure=(error,candidate);return Err(failure);}
    let verified={let borrowed=&candidate;super::verify::verify_frozen(request,borrowed,qv,qe,bitmap,vertex_lane,edge_lane,cancel)};
    if let Err(error)=verified{let failure=(error,candidate);return Err(failure);}
    let handed=handoff_checked(request,candidate,cancel);handed
}
/// 唯一初次签发点；worker已成功且全部片/Source/map/scratch借用结束。
fn handoff_checked<'q,'a,'i,'l>(request:&'q DirectedRenumberingRequest<'a,'i>,
    candidate:BudgetedBuffer<'l,u64,Frozen>,cancel:CancellationToken<'_>)
    ->core::result::Result<CheckedDirectedRenumberedGraph<'q,'a,'i,'l>,(Error,BudgetedBuffer<'l,u64,Frozen>)>{
    let observed=observe(cancel);
    if let Err(error)=observed{let failure=(error,candidate);return Err(failure);}
    let assembled=CheckedDirectedRenumberedGraph{request,candidate};Ok(assembled)
}
