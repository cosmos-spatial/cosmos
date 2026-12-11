//! 十三完整父及实际串行旧链，报价不是机器栈或平台内部成本。
use cosmos_foundation::{CancellationState as CS,CancellationToken as T,Error,ErrorCode,Result as R,checked::checked_add};
use cosmos_graph_schema::{DirectedGraphSource as S,VertexKind as V,EdgeKind as E};
use cosmos_index::{Domain as D,PermutationView as M,permutation_control_cost,u64_schema_support_costs,u8_bitmap_check_support_costs};
use cosmos_memory::{BufferLayout as X,Building,LoanBuffer as L,loan_control_costs};
use cosmos_runtime::{BudgetedBuffer as W,ResourceLedger as Ledger,LedgerSnapshot as Snapshot,two_buffer_control_cost,resource_entry_control_cost};
use cosmos_graph_producer::directed_renumbered_endpoints_producer_control_cost;
use cosmos_graph_checker::directed_endpoint_renumbering_control_cost;
use super::{host::{Plan,Outcome},arithmetic::{size as s,sum,maximum}};
pub(super) const fn frames()->[Option<u64>;13]{[
 sum(&[(4,s::<&[u64]>()),(1,s::<&CS>()),(13,s::<u64>()),(1,s::<T<'_>>()),(1,s::<usize>()),(1,s::<Option<u64>>()),(1,s::<R<u64>>()),(2,s::<Error>()),(1,s::<R<Plan>>()),(1,s::<Plan>()),(2,s::<X<u64>>()),(1,s::<X<u8>>()),(1,s::<R<Ledger>>()),(1,s::<Ledger>()),(1,s::<&Ledger>()),(2,s::<R<()>>()),(2,s::<R<Outcome>>())]),
 sum(&[(4,s::<&[u64]>()),(2,s::<u64>()),(1,s::<Option<u64>>()),(2,s::<R<u64>>()),(2,s::<Error>())]),
 sum(&[(1,s::<&[u64]>()),(2,s::<usize>()),(2,s::<u64>()),(1,s::<Option<u64>>()),(2,s::<R<u64>>()),(2,s::<Error>())]),
 sum(&[(4,s::<u64>()),(1,s::<bool>()),(1,s::<R<X<u64>>>()),(2,s::<X<u64>>()),(1,s::<R<X<u8>>>()),(1,s::<X<u8>>()),(1,s::<R<usize>>()),(1,s::<usize>()),(1,s::<Option<u64>>()),(1,s::<R<u64>>()),(1,s::<Plan>()),(1,s::<R<Plan>>()),(2,s::<Error>())]),
 sum(&[(2,s::<Error>()),(2,s::<R<u64>>()),(3,s::<u64>()),(1,s::<bool>()),(1,s::<Option<u64>>())]),
 sum(&[(1,s::<u64>()),(4,s::<&[u64]>()),(2,s::<X<u64>>()),(1,s::<X<u8>>()),(1,s::<&Ledger>()),(1,s::<T<'_>>()),(1,s::<R<S<'_>>>()),(1,s::<S<'_>>()),(1,s::<&S<'_>>()),(1,s::<R<W<'_,u64,Building>>>()),(4,s::<W<'_,u64,Building>>()),(1,s::<R<W<'_,u8,Building>>>()),(1,s::<W<'_,u8,Building>>()),(2,s::<R<()>>()),(1,s::<Error>())]),
 sum(&[(2,s::<&S<'_>>()),(4,s::<&[u64]>()),(4,s::<&mut W<'_,u64,Building>>()),(1,s::<&mut W<'_,u8,Building>>()),(1,s::<T<'_>>()),(2,s::<L<'_,u64>>()),(1,s::<&D<V>>()),(1,s::<u64>()),(1,s::<R<S<'_>>>()),(1,s::<S<'_>>()),(3,s::<R<()>>()),(1,s::<Error>())]),
 sum(&[(1,s::<&S<'_>>()),(2,s::<&[u64]>()),(2,s::<&mut W<'_,u64,Building>>()),(1,s::<&mut W<'_,u8,Building>>()),(2,s::<&mut L<'_,u64>>()),(1,s::<T<'_>>()),(2,s::<&D<V>>()),(2,s::<&D<E>>()),(2,s::<u64>()),(1,s::<D<V>>()),(1,s::<D<E>>()),(2,s::<L<'_,u64>>()),(2,s::<L<'_,u8>>()),(1,s::<R<M<'_,'_,'_,'_,V>>>()),(1,s::<M<'_,'_,'_,'_,V>>()),(1,s::<R<M<'_,'_,'_,'_,E>>>()),(1,s::<M<'_,'_,'_,'_,E>>()),(1,s::<&M<'_,'_,'_,'_,V>>()),(1,s::<&M<'_,'_,'_,'_,E>>()),(2,s::<R<()>>()),(1,s::<Error>())]),
 sum(&[(2,s::<&S<'_>>()),(2,s::<&[u64]>()),(2,s::<&mut W<'_,u64,Building>>()),(1,s::<&mut W<'_,u8,Building>>()),(1,s::<T<'_>>()),(2,s::<&D<V>>()),(2,s::<&D<E>>()),(2,s::<L<'_,u64>>()),(2,s::<L<'_,u8>>()),(1,s::<R<M<'_,'_,'_,'_,V>>>()),(1,s::<M<'_,'_,'_,'_,V>>()),(1,s::<R<M<'_,'_,'_,'_,E>>>()),(1,s::<M<'_,'_,'_,'_,E>>()),(1,s::<&M<'_,'_,'_,'_,V>>()),(1,s::<&M<'_,'_,'_,'_,E>>()),(2,s::<R<()>>()),(1,s::<Error>())]),
 sum(&[(4,s::<R<()>>()),(1,s::<&Ledger>()),(1,s::<T<'_>>()),(3,s::<Error>()),(1,s::<Snapshot>()),(1,s::<Outcome>()),(1,s::<R<Outcome>>())]),
 sum(&[(1,s::<W<'_,u64,Building>>()),(1,s::<()>() )]),
 sum(&[(1,s::<W<'_,u8,Building>>()),(1,s::<()>() )]),
 sum(&[(1,s::<T<'_>>()),(1,s::<bool>()),(1,s::<Error>()),(1,s::<R<()>>())]),
]}
pub(super) const fn parent()->Option<u64>{let f=frames();sum(&[(1,f[0]),(1,f[1]),(1,f[2]),(1,f[3]),(1,f[4]),(1,f[5]),(1,f[6]),(1,f[7]),(1,f[8]),(1,f[9]),(1,f[10]),(1,f[11]),(1,f[12])])}
pub(super) const fn q_token()->Option<u64>{sum(&[(1,s::<&CS>()),(1,s::<Option<&CS>>()),(1,s::<T<'_>>())])}
/// 三完整来源整体成功后投影；包括两个实际 Q03B 和输出 Loan.slice。
pub(super) const fn k()->Option<u64>{
 let schema=match u64_schema_support_costs::<V,E>(){Some(value)=>value,None=>return None};
 let bitmap=match u8_bitmap_check_support_costs(){Some(value)=>value,None=>return None};
 let wide=match loan_control_costs::<u64>(){Some(value)=>value,None=>return None};
 maximum(&[Some(schema.two_buffer_cost_query),Some(bitmap.bytes),Some(bitmap.layout),Some(bitmap.two_buffer_cost_query),Some(wide.slice),q_token()])
}
/// E=十三父全和+完整实际串行子链峰值；所有未知/溢出拒绝，O(1)，无申请。
pub(super) fn host_control_cost()->R<u64>{
 let size_error=Error::new(ErrorCode::RepresentationCapacityExceeded);
 let mut numeric=directed_renumbered_endpoints_producer_control_cost();let mut child=numeric?;
 numeric=directed_endpoint_renumbering_control_cost();let mut candidate=numeric?;let mut larger=candidate>child;if larger{child=candidate;}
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
