use cosmos_foundation::Result;
use cosmos_memory::SharedControlLayout;
use cosmos_graph_schema::OwnedSourceTreeLayout;
use super::{types::ReadPlan,cost::{add,control_cost,require_lifetime_static}};
/// 尚无G时先规划真实三键完整payload/control与读报价；D=0，R=L=B+E。
/// O(1)，无owner清理缺口，未知/溢出真实失败，无宽余量。
pub(in crate::tree::owned::terminal::contract) fn plan()->Result<ReadPlan>{
 let _cover:u64=const{require_lifetime_static()};
 let requested=OwnedSourceTreeLayout::new(3);let layout=match requested{Ok(matched)=>matched,Err(error)=>return Err(error)};
 let layout_ref=&layout;let allocation=layout_ref.allocation_layout();let allocation_ref=&allocation;let df=allocation_ref.allocation_bytes();
 let requested_control=SharedControlLayout::<u64>::for_type();let control_layout=match requested_control{Ok(matched)=>matched,Err(error)=>return Err(error)};
 let control_ref=&control_layout;let dc=control_ref.allocation_bytes();
 let combined=add(df,dc);let borrowed=match combined{Ok(matched)=>matched,Err(error)=>return Err(error)};
 let quoted=control_cost();let control=match quoted{Ok(matched)=>matched,Err(error)=>return Err(error)};
 let total=add(borrowed,control);let limit=match total{Ok(matched)=>matched,Err(error)=>return Err(error)};
 let plan=ReadPlan{borrowed,control,limit};Ok(plan)
}
