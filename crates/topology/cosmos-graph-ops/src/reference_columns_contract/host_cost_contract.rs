//! 独立u128宿主逐槽、完整来源与全部实际Q参考。
extern crate std;
use cosmos_foundation::{CancellationState as CS,CancellationToken as T,Error,Result as R};
use cosmos_graph_schema::{DirectedGraphSource as S,VertexKind as V,EdgeKind as E,EdgeVertexReferenceView as F,PartialVertexEdgeReferenceView as P};
use cosmos_index::{Domain as D,PermutationView as M,permutation_control_cost,u64_schema_support_costs,u8_bitmap_check_support_costs};
use cosmos_memory::{BufferLayout as X,Building,LoanBuffer as L,loan_control_costs};
use cosmos_runtime::{BudgetedBuffer as W,ResourceLedger as Ledger,LedgerSnapshot as Snapshot,two_buffer_control_cost,resource_entry_control_cost};
use super::{host::{Plan,Outcome},host_cost};fn s<A>()->u128{core::mem::size_of::<A>() as u128}
#[test]fn independent_u128_thirteen_parents_complete_k_each_q_b_d_e(){
 let outer=8*s::<&[u64]>()+s::<&[u8]>()+s::<&CS>()+16*s::<u64>()+s::<T<'_>>()+s::<usize>()+s::<Option<u64>>()+s::<R<u64>>()+2*s::<Error>()+s::<R<Plan>>()+s::<Plan>()+2*s::<X<u64>>()+2*s::<X<u8>>()+s::<R<Ledger>>()+s::<Ledger>()+s::<&Ledger>()+2*s::<R<()>>()+2*s::<R<Outcome>>();
 let borrowed=8*s::<&[u64]>()+s::<&[u8]>()+2*s::<u64>()+s::<Option<u64>>()+2*s::<R<u64>>()+2*s::<Error>();
 let col64=s::<&[u64]>()+2*s::<usize>()+2*s::<u64>()+s::<Option<u64>>()+2*s::<R<u64>>()+2*s::<Error>();let col8=s::<&[u8]>()+2*s::<usize>()+2*s::<u64>()+s::<Option<u64>>()+2*s::<R<u64>>()+2*s::<Error>();
 let plan=4*s::<u64>()+s::<bool>()+s::<R<X<u64>>>()+2*s::<X<u64>>()+s::<R<X<u8>>>()+2*s::<X<u8>>()+s::<R<usize>>()+s::<usize>()+s::<Option<u64>>()+s::<R<u64>>()+s::<Plan>()+s::<R<Plan>>()+2*s::<Error>();
 let query=2*s::<Error>()+2*s::<R<u64>>()+3*s::<u64>()+s::<bool>()+s::<Option<u64>>();
 let run=2*s::<u64>()+8*s::<&[u64]>()+s::<&[u8]>()+2*s::<X<u64>>()+2*s::<X<u8>>()+s::<&Ledger>()+s::<T<'_>>()+2*s::<R<S<'_>>>()+2*s::<S<'_>>()+2*s::<&S<'_>>()+s::<R<F<'_,'_,'_>>>()+s::<F<'_,'_,'_>>()+s::<R<P<'_,'_,'_,'_>>>()+s::<P<'_,'_,'_,'_>>()+s::<&F<'_,'_,'_>>()+s::<&P<'_,'_,'_,'_>>()+s::<R<W<'_,u64,Building>>>()+4*s::<W<'_,u64,Building>>()+s::<R<W<'_,u8,Building>>>()+2*s::<W<'_,u8,Building>>()+2*s::<R<()>>()+s::<Error>();
 let maps=2*s::<&S<'_>>()+2*s::<&[u64]>()+s::<&F<'_,'_,'_>>()+s::<&P<'_,'_,'_,'_>>()+4*s::<&mut W<'_,u64,Building>>()+2*s::<&mut W<'_,u8,Building>>()+s::<T<'_>>()+2*s::<&D<V>>()+2*s::<&D<E>>()+2*s::<L<'_,u64>>()+2*s::<L<'_,u8>>()+s::<R<M<'_,'_,'_,'_,V>>>()+s::<M<'_,'_,'_,'_,V>>()+s::<R<M<'_,'_,'_,'_,E>>>()+s::<M<'_,'_,'_,'_,E>>()+s::<&M<'_,'_,'_,'_,V>>()+s::<&M<'_,'_,'_,'_,E>>()+2*s::<R<()>>()+s::<Error>();
 let refs=2*s::<&S<'_>>()+s::<&M<'_,'_,'_,'_,V>>()+s::<&M<'_,'_,'_,'_,E>>()+2*s::<&F<'_,'_,'_>>()+2*s::<&P<'_,'_,'_,'_>>()+2*s::<&mut W<'_,u64,Building>>()+s::<&mut W<'_,u8,Building>>()+s::<T<'_>>()+2*s::<L<'_,u64>>()+s::<L<'_,u8>>()+2*s::<&[u64]>()+s::<&[u8]>()+s::<R<F<'_,'_,'_>>>()+s::<F<'_,'_,'_>>()+s::<R<P<'_,'_,'_,'_>>>()+s::<P<'_,'_,'_,'_>>()+3*s::<R<()>>()+s::<Error>();
 let finish=4*s::<R<()>>()+s::<&Ledger>()+s::<T<'_>>()+3*s::<Error>()+s::<Snapshot>()+s::<Outcome>()+s::<R<Outcome>>();
 let drop64=s::<W<'_,u64,Building>>()+s::<()>();let drop8=s::<W<'_,u8,Building>>()+s::<()>();let observe=s::<T<'_>>()+s::<bool>()+s::<Error>()+s::<R<()>>();
 let h=[outer,borrowed,col64,col8,plan,query,run,maps,refs,finish,drop64,drop8,observe];assert_eq!(host_cost::frames().map(|v|u128::from(v.unwrap())),h);let a:u128=h.iter().sum();assert_eq!(u128::from(host_cost::parent().unwrap()),a);
 let qtoken=s::<&CS>()+s::<Option<&CS>>()+s::<T<'_>>();assert_eq!(u128::from(host_cost::q_token().unwrap()),qtoken);
 let schema=u64_schema_support_costs::<V,E>().unwrap();let bitmap=u8_bitmap_check_support_costs().unwrap();let l64=loan_control_costs::<u64>().unwrap();let l8=loan_control_costs::<u8>().unwrap();
 let k=[u128::from(schema.two_buffer_cost_query),u128::from(bitmap.bytes),u128::from(bitmap.layout),u128::from(bitmap.two_buffer_cost_query),u128::from(l64.slice),u128::from(l8.slice),qtoken,s::<usize>()].into_iter().max().unwrap();assert_eq!(u128::from(host_cost::k().unwrap()),k);
 let cb=u128::from(cosmos_graph_producer::directed_reference_columns_producer_control_cost().unwrap());let cc=u128::from(cosmos_graph_checker::directed_reference_columns_renumbering_control_cost().unwrap());let cs=u128::from(cosmos_graph_schema::directed_reference_property_control_cost().unwrap());let g=u128::from(cosmos_graph_schema::directed_topology_schema_control_cost().unwrap());
 let pv=u128::from(permutation_control_cost::<V>().unwrap());let pe=u128::from(permutation_control_cost::<E>().unwrap());let e64=u128::from(two_buffer_control_cost::<u64>().unwrap());let e8=u128::from(two_buffer_control_cost::<u8>().unwrap());let j64=u128::from(resource_entry_control_cost::<u64>().unwrap());let j8=u128::from(resource_entry_control_cost::<u8>().unwrap());let child=[cb,cc,pv,pe,e64,e8,j64,j8,k].into_iter().max().unwrap();let e=u128::from(host_cost::host_control_cost().unwrap());assert_eq!(e,a+child);
 let qo=observe+g;let qc64=col64+g;let qc8=col8+g.max(s::<usize>()).max(s::<&[u8]>()+s::<usize>());let qb=borrowed+g.max(qc64).max(qc8);
 let qp=plan+g.max(u128::from(bitmap.bytes)).max(u128::from(bitmap.layout));
 let qh=query+[cb,cc,pv,pe,u128::from(schema.two_buffer_cost_query),u128::from(bitmap.two_buffer_cost_query),j64,j8,g].into_iter().max().unwrap();
 let qd64=drop64+e64;let qd8=drop8+e8;
 let qr=refs+[j64,j8,u128::from(l64.slice),u128::from(l8.slice),cb,cs,cc].into_iter().max().unwrap();
 let qm=maps+g.max(j64).max(j8).max(pv).max(pe).max(qr);let qrun=run+g.max(cs).max(e64).max(e8).max(qm).max(qd64).max(qd8);
 let qf=finish+j64.max(j8).max(qo);let qouter=outer+[qtoken,qo,qb,qp,qh,g,u128::from(bitmap.layout),j64,j8,qrun,qf].into_iter().max().unwrap();
 let q=[qouter,qb,qc64,qc8,qp,qh,qrun,qm,qr,qf,qd64,qd8,qo];for peak in q{assert!(peak<=e);}
 let(v,ed,bits,p)=super::host::workspace_plan(4,4).unwrap();assert_eq!([v.allocation_bytes(),ed.allocation_bytes(),bits.allocation_bytes(),p.allocation_bytes()],[32,32,1,4]);let d=2*u128::from(v.allocation_bytes())+2*u128::from(ed.allocation_bytes())+u128::from(bits.allocation_bytes())+u128::from(p.allocation_bytes());assert_eq!(d,133);
 std::println!("09E Host H={h:?}; Ahost={a}; K={k}; E={e}; B={}; D={d}; Q={q:?}",32*s::<u64>()+4*s::<u8>()+s::<CS>());
}
#[test]fn strict_unknown_zero_unknown_mul_add_overflow_and_layout_rejection(){
 use super::arithmetic::{sum,maximum};assert_eq!(sum(&[(1,Some(1)),(1,None)]),None);assert_eq!(sum(&[(0,None)]),None);assert_eq!(sum(&[(2,Some(u64::MAX))]),None);assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);assert_eq!(maximum(&[Some(u64::MAX),None]),None);assert!(super::host::workspace_plan(u64::MAX,0).is_err());
}
