//! 十二宿主父全加；七owner全部持续计入，旧串行调用峰值另加。
use cosmos_foundation::{CancellationState as CS,CancellationToken as T,Error,ErrorCode,Result as R,checked::checked_add};
use cosmos_graph_schema::{DirectedGraphSource as S,VertexKind as V,EdgeKind as E,OriginalSourceKind as O,VertexOriginsView as OV,EdgeOriginsView as OE};
use cosmos_index::{Domain as D,PermutationView as M,permutation_control_cost,u64_schema_support_costs,u8_bitmap_check_support_costs};
use cosmos_memory::{BufferLayout as X,Building,LoanBuffer as L,loan_control_costs};
use cosmos_runtime::{BudgetedBuffer as W,ResourceLedger as Ledger,LedgerSnapshot as Snapshot,two_buffer_control_cost,resource_entry_control_cost};
use cosmos_graph_producer::directed_origins_producer_control_cost;
use cosmos_graph_checker::directed_origins_renumbering_control_cost;
use super::host::{Plan,Outcome};
use super::arithmetic::{size as s,sum,maximum};
pub(super) const fn frames()->[Option<u64>;12]{[
sum(&[(10,s::<&[u64]>()),(1,s::<&CS>()),(20,s::<u64>()),(1,s::<T<'_>>()),(1,s::<usize>()),(1,s::<Option<u64>>()),(1,s::<R<u64>>()),(2,s::<Error>()),(1,s::<R<Plan>>()),(1,s::<Plan>()),(6,s::<X<u64>>()),(1,s::<X<u8>>()),(1,s::<R<Ledger>>()),(1,s::<Ledger>()),(1,s::<&Ledger>()),(2,s::<R<()>>()),(2,s::<R<Outcome>>())]),
sum(&[(10,s::<&[u64]>()),(2,s::<u64>()),(1,s::<Option<u64>>()),(2,s::<R<u64>>()),(2,s::<Error>())]),
sum(&[(1,s::<&[u64]>()),(2,s::<usize>()),(2,s::<u64>()),(1,s::<Option<u64>>()),(2,s::<R<u64>>()),(2,s::<Error>())]),
sum(&[(8,s::<u64>()),(1,s::<bool>()),(1,s::<R<X<u64>>>()),(6,s::<X<u64>>()),(1,s::<R<X<u8>>>()),(1,s::<X<u8>>()),(1,s::<R<usize>>()),(1,s::<usize>()),(1,s::<Option<u64>>()),(1,s::<R<u64>>()),(1,s::<Plan>()),(1,s::<R<Plan>>()),(2,s::<Error>())]),
sum(&[(2,s::<Error>()),(2,s::<R<u64>>()),(3,s::<u64>()),(1,s::<bool>()),(1,s::<Option<u64>>())]),
sum(&[(3,s::<u64>()),(10,s::<&[u64]>()),(6,s::<X<u64>>()),(1,s::<X<u8>>()),(1,s::<&Ledger>()),(1,s::<T<'_>>()),(2,s::<R<S<'_>>>()),(2,s::<S<'_>>()),(2,s::<&S<'_>>()),(1,s::<D<O>>()),(1,s::<&D<O>>()),(1,s::<R<OV<'_,'_,'_,'_>>>()),(1,s::<OV<'_,'_,'_,'_>>()),(1,s::<R<OE<'_,'_,'_,'_>>>()),(1,s::<OE<'_,'_,'_,'_>>()),(1,s::<&OV<'_,'_,'_,'_>>()),(1,s::<&OE<'_,'_,'_,'_>>()),(1,s::<R<W<'_,u64,Building>>>()),(6,s::<W<'_,u64,Building>>()),(1,s::<R<W<'_,u8,Building>>>()),(1,s::<W<'_,u8,Building>>()),(2,s::<R<()>>()),(1,s::<Error>())]),
sum(&[(2,s::<&S<'_>>()),(2,s::<&[u64]>()),(1,s::<&D<O>>()),(1,s::<&OV<'_,'_,'_,'_>>()),(1,s::<&OE<'_,'_,'_,'_>>()),(6,s::<&mut W<'_,u64,Building>>()),(1,s::<&mut W<'_,u8,Building>>()),(1,s::<T<'_>>()),(2,s::<&D<V>>()),(2,s::<&D<E>>()),(2,s::<L<'_,u64>>()),(2,s::<L<'_,u8>>()),(1,s::<R<M<'_,'_,'_,'_,V>>>()),(1,s::<M<'_,'_,'_,'_,V>>()),(1,s::<R<M<'_,'_,'_,'_,E>>>()),(1,s::<M<'_,'_,'_,'_,E>>()),(1,s::<&M<'_,'_,'_,'_,V>>()),(1,s::<&M<'_,'_,'_,'_,E>>()),(2,s::<R<()>>()),(1,s::<Error>())]),
sum(&[(2,s::<&S<'_>>()),(1,s::<&M<'_,'_,'_,'_,V>>()),(1,s::<&M<'_,'_,'_,'_,E>>()),(1,s::<&D<O>>()),(2,s::<&OV<'_,'_,'_,'_>>()),(2,s::<&OE<'_,'_,'_,'_>>()),(4,s::<&mut W<'_,u64,Building>>()),(1,s::<T<'_>>()),(4,s::<L<'_,u64>>()),(4,s::<&[u64]>()),(1,s::<R<OV<'_,'_,'_,'_>>>()),(1,s::<OV<'_,'_,'_,'_>>()),(1,s::<R<OE<'_,'_,'_,'_>>>()),(1,s::<OE<'_,'_,'_,'_>>()),(3,s::<R<()>>()),(1,s::<Error>())]),
sum(&[(4,s::<R<()>>()),(1,s::<&Ledger>()),(1,s::<T<'_>>()),(3,s::<Error>()),(1,s::<Snapshot>()),(1,s::<Outcome>()),(1,s::<R<Outcome>>())]),
sum(&[(1,s::<W<'_,u64,Building>>()),(1,s::<()>())]),
sum(&[(1,s::<W<'_,u8,Building>>()),(1,s::<()>())]),
sum(&[(1,s::<T<'_>>()),(1,s::<bool>()),(1,s::<Error>()),(1,s::<R<()>>())])
]}
pub(super) const fn parent()->Option<u64>{let h=frames();sum(&[(1,h[0]),(1,h[1]),(1,h[2]),(1,h[3]),(1,h[4]),(1,h[5]),(1,h[6]),(1,h[7]),(1,h[8]),(1,h[9]),(1,h[10]),(1,h[11])])}
pub(super) const fn q_token()->Option<u64>{sum(&[(1,s::<&CS>()),(1,s::<Option<&CS>>()),(1,s::<T<'_>>())])}
/// 三完整支持记录先成功，两个Q03B、真实Loan64.slice及token链全部计。
pub(super) const fn k()->Option<u64>{
 let schema=match u64_schema_support_costs::<V,E>(){Some(value)=>value,None=>return None};
 let bitmap=match u8_bitmap_check_support_costs(){Some(value)=>value,None=>return None};
 let wide=match loan_control_costs::<u64>(){Some(value)=>value,None=>return None};
 maximum(&[Some(schema.two_buffer_cost_query),Some(bitmap.bytes),Some(bitmap.layout),Some(bitmap.two_buffer_cost_query),Some(wide.slice),q_token()])
}
/// E=Ahost+完整串行链最大值，未知/溢出容量错；O(1)/无申请，非机器栈报价。
pub(super) fn host_control_cost()->R<u64>{
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
 let mut numeric=directed_origins_producer_control_cost();let mut child=numeric?;
 numeric=directed_origins_renumbering_control_cost();let mut candidate=numeric?;let mut larger=candidate>child;if larger{child=candidate;}
 numeric=two_buffer_control_cost::<u64>();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
 numeric=two_buffer_control_cost::<u8>();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
 numeric=resource_entry_control_cost::<u64>();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
 numeric=resource_entry_control_cost::<u8>();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
 numeric=permutation_control_cost::<V>();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
 numeric=permutation_control_cost::<E>();candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
 let mut checked=const{k()};numeric=checked.ok_or(size_error);candidate=numeric?;larger=candidate>child;if larger{child=candidate;}
 checked=const{parent()};numeric=checked.ok_or(size_error);let parent=numeric?;
 checked=checked_add(parent,child);numeric=checked.ok_or(size_error);numeric
}
