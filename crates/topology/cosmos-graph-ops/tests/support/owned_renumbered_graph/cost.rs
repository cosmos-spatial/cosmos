//! 普通宿主十父，按完整参数/局部/聚合返回和传播Error计；不按优化删槽。
use cosmos_foundation::{CancellationState as State,CancellationToken as Tok,Error,ErrorCode,Result as R};
use cosmos_graph_schema::*;
use cosmos_graph_checker::{DirectedRenumberedGraphResult as Obj,PreparedDirectedRenumberedGraph as Prep};
use cosmos_index::Domain;
use cosmos_memory::{BufferLayout,SharedControlLayout};
use cosmos_runtime::{ResourceLedger,LedgerSnapshot};
use super::{planning::{Plan,Peak},finish::Outcome};
type A=&'static[u64];type A8=&'static[u8];type X64=BufferLayout<u64>;type X8=BufferLayout<u8>;type SC=SharedControlLayout<u64>;type S=DirectedGraphSource<'static>;type Req=DirectedRenumberingRequest<'static,'static>;
type VF=VertexU64PropertyView<'static,'static,'static>;type VP=PartialVertexU64PropertyView<'static,'static,'static,'static>;type EF=EdgeU64PropertyView<'static,'static,'static>;type EP=PartialEdgeU64PropertyView<'static,'static,'static,'static>;type VO=VertexOriginsView<'static,'static,'static,'static>;type EO=EdgeOriginsView<'static,'static,'static,'static>;type EV=EdgeVertexReferenceView<'static,'static,'static>;type VE=PartialVertexEdgeReferenceView<'static,'static,'static,'static>;
const fn s<T>()->Option<u64>{let n=core::mem::size_of::<T>();if usize::BITS>64&&n>u64::MAX as usize{None}else{Some(n as u64)}}
pub const fn sum(terms:&[(u64,Option<u64>)])->Option<u64>{let mut total=0u64;let mut at=0;while at<terms.len(){let v=match terms[at].1{Some(v)=>v,None=>return None};let v=match v.checked_mul(terms[at].0){Some(v)=>v,None=>return None};total=match total.checked_add(v){Some(v)=>v,None=>return None};at+=1;}Some(total)}
pub const fn maximum(values:&[Option<u64>])->Option<u64>{let mut at=0;let mut top=0;while at<values.len(){let value=match values[at]{Some(v)=>v,None=>return None};if value>top{top=value;}at+=1;}Some(top)}
pub const fn h_outer()->Option<u64>{sum(&[(14,s::<u64>()),(14,s::<A>()),(3,s::<A8>()),(1,s::<&State>()),(1,s::<Tok<'_>>()),(1,s::<R<()>>()),(3,s::<Error>()),(1,s::<usize>()),(1,s::<Option<u64>>()),(1,s::<R<u64>>()),(1,s::<R<Plan>>()),(1,s::<Plan>()),(1,s::<&Plan>()),(1,s::<R<Peak>>()),(1,s::<Peak>()),(1,s::<(u64,u64)>()),(1,s::<R<ResourceLedger>>()),(1,s::<ResourceLedger>()),(1,s::<&ResourceLedger>()),(1,s::<R<Prep<'static>>>()),(2,s::<R<Outcome>>())])}
pub const fn h_borrowed()->Option<u64>{sum(&[(14,s::<A>()),(3,s::<A8>()),(3,s::<u64>()),(1,s::<usize>()),(1,s::<Option<u64>>()),(2,s::<R<u64>>()),(2,s::<Error>())])}
pub const fn h_column64()->Option<u64>{sum(&[(1,s::<A>()),(2,s::<usize>()),(2,s::<u64>()),(1,s::<Option<u64>>()),(2,s::<R<u64>>()),(2,s::<Error>())])}
pub const fn h_column8()->Option<u64>{sum(&[(1,s::<A8>()),(2,s::<usize>()),(2,s::<u64>()),(1,s::<Option<u64>>()),(2,s::<R<u64>>()),(2,s::<Error>())])}
pub const fn h_plan()->Option<u64>{sum(&[(8,s::<u64>()),(2,s::<Error>()),(1,s::<bool>()),(1,s::<R<usize>>()),(1,s::<usize>()),(1,s::<Option<u64>>()),(1,s::<R<u64>>()),(1,s::<R<X64>>()),(1,s::<R<X8>>()),(6,s::<X64>()),(3,s::<X8>()),(1,s::<R<DirectedRenumberedGraphLayout>>()),(1,s::<DirectedRenumberedGraphLayout>()),(1,s::<R<SC>>()),(1,s::<SC>()),(1,s::<Plan>()),(1,s::<R<Plan>>())])}
pub const fn h_bound()->Option<u64>{sum(&[(1,s::<&Plan>()),(6,s::<&X64>()),(3,s::<&X8>()),(1,s::<&DirectedRenumberedGraphLayout>()),(1,s::<&SC>()),(1,s::<X64>()),(1,s::<&X64>()),(22,s::<u64>()),(1,s::<bool>()),(1,s::<Option<u64>>()),(1,s::<R<u64>>()),(2,s::<Error>()),(1,s::<Peak>()),(1,s::<R<Peak>>())])}
pub const fn h_inputs()->Option<u64>{sum(&[(2,s::<u64>()),(14,s::<A>()),(3,s::<A8>()),(1,s::<&ResourceLedger>()),(1,s::<Tok<'_>>()),(1,s::<R<()>>()),(1,s::<R<S>>()),(1,s::<S>()),(1,s::<&S>()),(1,s::<Domain<OriginalSourceKind>>()),(1,s::<&Domain<OriginalSourceKind>>()),(1,s::<R<VF>>()),(1,s::<VF>()),(1,s::<&VF>()),(1,s::<R<VP>>()),(1,s::<VP>()),(1,s::<&VP>()),(1,s::<R<EF>>()),(1,s::<EF>()),(1,s::<&EF>()),(1,s::<R<EP>>()),(1,s::<EP>()),(1,s::<&EP>()),(1,s::<R<VO>>()),(1,s::<VO>()),(1,s::<&VO>()),(1,s::<R<EO>>()),(1,s::<EO>()),(1,s::<&EO>()),(1,s::<R<EV>>()),(1,s::<EV>()),(1,s::<&EV>()),(1,s::<R<VE>>()),(1,s::<VE>()),(1,s::<&VE>()),(1,s::<R<Req>>()),(1,s::<Req>()),(1,s::<&Req>()),(2,s::<R<Prep<'static>>>()),(1,s::<Error>())])}
pub const fn h_finish()->Option<u64>{sum(&[(1,s::<R<Prep<'static>>>()),(1,s::<&ResourceLedger>()),(1,s::<Tok<'_>>()),(1,s::<Prep<'static>>()),(1,s::<core::result::Result<Obj,(Error,Prep<'static>)>>()),(1,s::<Obj>()),(1,s::<(Error,Prep<'static>)>()),(3,s::<Error>()),(1,s::<Prep<'static>>()),(1,s::<R<Obj>>()),(1,s::<&R<Obj>>()),(1,s::<bool>()),(1,s::<R<()>>()),(1,s::<LedgerSnapshot>()),(1,s::<Outcome>()),(1,s::<R<Outcome>>())])}
pub const fn h_query()->Option<u64>{sum(&[(2,s::<Error>()),(2,s::<R<u64>>()),(4,s::<u64>()),(1,s::<bool>()),(1,s::<Option<u64>>())])}
pub const fn h_observe()->Option<u64>{sum(&[(1,s::<Tok<'_>>()),(1,s::<bool>()),(1,s::<Error>()),(1,s::<R<()>>())])}
pub const fn parent()->Option<u64>{sum(&[(1,h_outer()),(1,h_borrowed()),(1,h_column64()),(1,h_column8()),(1,h_plan()),(1,h_bound()),(1,h_inputs()),(1,h_finish()),(1,h_query()),(1,h_observe())])}
pub const fn support()->Option<u64>{
    let schema=match cosmos_index::u64_schema_support_costs::<VertexKind,EdgeKind>(){Some(v)=>v,None=>return None};
    let bitmap=match cosmos_index::u8_bitmap_check_support_costs(){Some(v)=>v,None=>return None};
    maximum(&[Some(schema.scalar),Some(schema.layout),Some(schema.two_buffer_cost_query),Some(bitmap.bytes),Some(bitmap.layout),Some(bitmap.two_buffer_cost_query),
        cosmos_memory::buffer_layout_for_capacity_control_cost::<u64>(),cosmos_memory::buffer_layout_for_capacity_control_cost::<u8>(),
        cosmos_memory::buffer_layout_allocation_bytes_control_cost::<u64>(),cosmos_memory::buffer_layout_allocation_bytes_control_cost::<u8>(),
        cosmos_memory::shared_control_layout_control_cost::<u64>(),
        cosmos_foundation::error_new_control_cost(),cosmos_foundation::cancellation_token_control_cost(),
        sum(&[(1,s::<&State>()),(1,s::<Option<&State>>()),(1,s::<Tok<'_>>())]),
        sum(&[(1,s::<&R<Obj>>()),(1,s::<bool>())])])
}
/// E=十父完整和+max(CO,KH)，不继承任何旧完整宿主总价；未知/溢出拒绝。
pub fn host_control_cost()->R<u64>{
    let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut numeric=const{parent()}.ok_or(size_error);let parent=numeric?;
    numeric=const{support()}.ok_or(size_error);let support=numeric?;
    let mut child=support;let mut candidate;let mut larger;let checked;
    numeric=cosmos_graph_ops::directed_renumbered_graph_operation_control_cost();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
    checked=parent.checked_add(child);numeric=checked.ok_or(size_error);numeric
}
