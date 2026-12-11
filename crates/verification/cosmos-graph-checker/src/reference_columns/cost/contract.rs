//! 独立u128逐实际父/各Q及完整来源投影参考，不调用生产聚合器生成期望。
extern crate std;
use cosmos_foundation::{CancellationToken as T,Error,Result as R};use cosmos_index::{Domain as D,Position as X,PermutationView as M};
use cosmos_graph_schema::{DirectedGraphSource as S,VertexKind as V,EdgeKind as E,EdgeVertexReferenceView as F,PartialVertexEdgeReferenceView as P};
fn s<A>()->u128{core::mem::size_of::<A>() as u128}

#[test]fn independent_u128_six_parents_old_09b_and_each_q(){
 let entry=2*s::<&S<'_>>()+s::<&M<'_,'_,'_,'_,V>>()+s::<&M<'_,'_,'_,'_,E>>()+2*s::<&F<'_,'_,'_>>()+2*s::<&P<'_,'_,'_,'_>>()+s::<T<'_>>()+2*s::<&D<V>>()+2*s::<&D<E>>()+3*s::<u64>()+s::<&mut u64>()+s::<R<bool>>()+s::<bool>()+2*s::<R<()>>()+s::<Error>();
 let vp=s::<&D<V>>()+s::<&D<E>>()+s::<&M<'_,'_,'_,'_,V>>()+s::<&M<'_,'_,'_,'_,E>>()+2*s::<&P<'_,'_,'_,'_>>();
 let ep=s::<&D<E>>()+s::<&D<V>>()+s::<&M<'_,'_,'_,'_,E>>()+s::<&M<'_,'_,'_,'_,V>>()+2*s::<&F<'_,'_,'_>>();
 let step=s::<T<'_>>()+5*s::<u64>()+s::<&mut u64>()+4*s::<bool>()+s::<R<()>>()+s::<R<bool>>()+s::<Error>();let vs=vp+step;let es=ep+step;
 let vi=vp+3*s::<u64>()+2*s::<R<X<'_,V>>>()+2*s::<X<'_,V>>()+2*s::<R<Option<X<'_,E>>>>()+2*s::<Option<X<'_,E>>>()+s::<R<X<'_,E>>>()+3*s::<X<'_,E>>()+s::<R<u64>>()+s::<bool>()+s::<R<()>>()+s::<Error>();
 let ei=ep+3*s::<u64>()+2*s::<R<X<'_,E>>>()+2*s::<X<'_,E>>()+3*s::<R<X<'_,V>>>()+3*s::<X<'_,V>>()+s::<R<u64>>()+s::<bool>()+s::<R<()>>()+s::<Error>();
 let query=2*s::<Error>()+2*s::<R<u64>>()+3*s::<u64>()+s::<bool>()+s::<Option<u64>>();
 let h=[entry,vs,es,vi,ei,query];use super::frames as f;let actual=[f::entry(),f::vertex_step(),f::edge_step(),f::vertex_item(),f::edge_item(),f::query()];assert_eq!(actual.map(|x|u128::from(x.unwrap())),h);let a:u128=h.iter().sum();assert_eq!(u128::from(super::parent::compute().unwrap()),a);
 let cs=u128::from(cosmos_graph_schema::directed_reference_property_control_cost().unwrap());let g=u128::from(cosmos_graph_schema::directed_topology_schema_control_cost().unwrap());let b=u128::from(crate::directed_endpoint_renumbering_control_cost().unwrap());let c=u128::from(super::directed_reference_columns_renumbering_control_cost().unwrap());assert_eq!(c,a+cs.max(b));
 let v=cosmos_index::permutation_read_support_costs::<V>().unwrap();let e=cosmos_index::permutation_read_support_costs::<E>().unwrap();let maps=u128::from(v.to_new.max(e.to_new));assert!(maps<=b);
 let qvi=vi+g.max(cs).max(maps);let qei=ei+g.max(cs).max(maps);let qvs=vs+g.max(qvi);let qes=es+g.max(qei);
 let q=[entry+b.max(cs).max(g).max(qvs).max(qes),qvs,qes,qvi,qei,query+b.max(cs).max(g)];for p in q{assert!(p<=c);}std::println!("09E Checker H={h:?}; AC={a}; C09B={b}; CC={c}; Q={q:?}");
}
#[test]fn strict_unknown_non_dominant_zero_and_overflow(){
 use super::arithmetic::{sum,maximum};assert_eq!(sum(&[(1,Some(1)),(1,None)]),None);assert_eq!(sum(&[(0,None)]),None);assert_eq!(sum(&[(2,Some(u64::MAX))]),None);assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);assert_eq!(maximum(&[Some(u64::MAX),None]),None);
}
