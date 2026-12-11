//! 独立u128逐实际父/各Q及完整来源投影参考，不调用生产聚合器生成期望。
extern crate std;
use cosmos_foundation::{CancellationToken as T,Error,Result as R};use cosmos_index::{Domain as D,Position as X,PermutationView as M};
use cosmos_graph_schema::{DirectedGraphSource as S,VertexKind as V,EdgeKind as E,EdgeVertexReferenceView as F,PartialVertexEdgeReferenceView as P};
use cosmos_memory::LoanBuffer as L;fn s<A>()->u128{core::mem::size_of::<A>() as u128}

#[test]fn independent_u128_six_parents_both_map_directions_loans_each_q(){
 let entry=2*s::<&S<'_>>()+s::<&M<'_,'_,'_,'_,V>>()+s::<&M<'_,'_,'_,'_,E>>()+s::<&F<'_,'_,'_>>()+s::<&P<'_,'_,'_,'_>>()+s::<&mut L<'_,u8>>()+2*s::<&mut L<'_,u64>>()+s::<T<'_>>()+2*s::<&D<V>>()+2*s::<&D<E>>()+2*s::<u64>()+s::<R<usize>>()+4*s::<usize>()+s::<&mut usize>()+2*s::<bool>()+s::<R<bool>>()+2*s::<R<()>>()+s::<Error>();
 let vp=s::<&D<V>>()+s::<&D<E>>()+s::<&M<'_,'_,'_,'_,V>>()+s::<&M<'_,'_,'_,'_,E>>()+s::<&P<'_,'_,'_,'_>>()+s::<&mut L<'_,u8>>()+s::<&mut L<'_,u64>>();
 let ep=s::<&D<E>>()+s::<&D<V>>()+s::<&M<'_,'_,'_,'_,E>>()+s::<&M<'_,'_,'_,'_,V>>()+s::<&F<'_,'_,'_>>()+s::<&mut L<'_,u64>>();
 let step=6*s::<usize>()+s::<&mut usize>()+s::<T<'_>>()+4*s::<bool>()+s::<R<()>>()+s::<R<bool>>()+s::<Error>();
 let vs=vp+step;let es=ep+step;
 let ve=vp+s::<usize>()+2*s::<R<u64>>()+2*s::<u64>()+2*s::<R<X<'_,V>>>()+2*s::<X<'_,V>>()+s::<R<Option<X<'_,E>>>>()+s::<Option<X<'_,E>>>()+s::<R<X<'_,E>>>()+2*s::<X<'_,E>>()+s::<u8>()+2*s::<R<()>>()+s::<Error>();
 let ee=ep+s::<usize>()+2*s::<R<u64>>()+2*s::<u64>()+2*s::<R<X<'_,E>>>()+2*s::<X<'_,E>>()+2*s::<R<X<'_,V>>>()+2*s::<X<'_,V>>()+2*s::<R<()>>()+s::<Error>();
 let query=2*s::<Error>()+2*s::<R<u64>>()+3*s::<u64>()+s::<bool>()+s::<Option<u64>>();
 let h=[entry,vs,es,ve,ee,query];use super::frames as f;let actual=[f::entry(),f::vertex_step(),f::edge_step(),f::vertex_emit(),f::edge_emit(),f::query()];assert_eq!(actual.map(|x|u128::from(x.unwrap())),h);
 let a:u128=h.iter().sum();assert_eq!(u128::from(super::parent::compute().unwrap()),a);
 let v=cosmos_index::permutation_read_support_costs::<V>().unwrap();let e=cosmos_index::permutation_read_support_costs::<E>().unwrap();let vo=u128::from(cosmos_index::permutation_to_old_control_cost::<V>().unwrap());let eo=u128::from(cosmos_index::permutation_to_old_control_cost::<E>().unwrap());
 let mb=[u128::from(v.check_domains),u128::from(v.to_new),vo,u128::from(e.check_domains),u128::from(e.to_new),eo].into_iter().max().unwrap();
 let w=cosmos_memory::loan_control_costs::<u64>().unwrap();let n=cosmos_memory::loan_control_costs::<u8>().unwrap();let lb=u128::from(w.len.max(w.capacity).max(w.truncate).max(w.append).max(n.len).max(n.capacity).max(n.truncate).max(n.append));
 assert_eq!(super::support::mappings(),Some(mb as u64));assert_eq!(super::support::loans(),Some(lb as u64));
 let cs=u128::from(cosmos_graph_schema::directed_reference_property_control_cost().unwrap());let g=u128::from(cosmos_graph_schema::directed_topology_schema_control_cost().unwrap());let c=u128::from(super::directed_reference_columns_producer_control_cost().unwrap());assert_eq!(c,a+cs.max(mb).max(lb));
 let qve=ve+g.max(cs).max(vo).max(u128::from(e.to_new)).max(u128::from(w.append)).max(u128::from(n.append));
 let qee=ee+g.max(cs).max(eo).max(u128::from(v.to_new)).max(u128::from(w.append));
 let qvs=vs+g.max(u128::from(w.len)).max(u128::from(n.len)).max(qve);let qes=es+g.max(u128::from(w.len)).max(qee);
 let q=[entry+g.max(cs).max(mb).max(lb).max(qvs).max(qes),qvs,qes,qve,qee,query+cs.max(g)];for p in q{assert!(p<=c);}std::println!("09E Producer H={h:?}; AB={a}; MB={mb}; LB={lb}; CB={c}; Q={q:?}");
}
#[test]fn strict_full_support_records_unknown_and_arithmetic(){
 use super::arithmetic::{sum,maximum};assert_eq!(sum(&[(0,None)]),None);assert_eq!(sum(&[(2,Some(u64::MAX))]),None);assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);assert_eq!(maximum(&[Some(u64::MAX),None]),None);
 assert_eq!(super::support::loan_quote(None,cosmos_memory::loan_control_costs::<u8>()),None);assert_eq!(super::support::loan_quote(cosmos_memory::loan_control_costs::<u64>(),None),None);
}
