extern crate std;
use core::mem::size_of;
use cosmos_foundation::{CancellationToken as T,Error,Result as R};
use cosmos_graph_schema::{DirectedGraphSource as S,VertexKind as V,EdgeKind as E,VertexU64PropertyView as FV,PartialVertexU64PropertyView as PV,EdgeU64PropertyView as FE,PartialEdgeU64PropertyView as PE,vertex_u64_property_control_cost,edge_u64_property_control_cost};
use cosmos_index::{Domain as D,Position as X,PermutationView as M};
fn s<A>()->u128{size_of::<A>() as u128}fn step<K,F,P>()->u128{s::<&D<K>>()+s::<&M<'_,'_,'_,'_,K>>()+2*s::<&F>()+2*s::<&P>()+s::<T<'_>>()+5*s::<u64>()+s::<&mut u64>()+4*s::<bool>()+s::<R<()>>()+s::<R<bool>>()+s::<Error>()}
fn item<K,F,P>()->u128{s::<&D<K>>()+s::<&M<'_,'_,'_,'_,K>>()+2*s::<&F>()+2*s::<&P>()+3*s::<u64>()+2*s::<R<X<'_,K>>>()+2*s::<X<'_,K>>()+2*s::<R<u64>>()+s::<bool>()+2*s::<R<Option<u64>>>()+2*s::<Option<u64>>()+2*s::<R<()>>()+s::<Error>()}
#[test]fn independent_u128_seven_complete_parents_and_endpoint_first_child(){
 let entry=2*s::<&S<'_>>()+s::<&M<'_,'_,'_,'_,V>>()+s::<&M<'_,'_,'_,'_,E>>()+2*s::<&FV<'_,'_,'_>>()+2*s::<&PV<'_,'_,'_,'_>>()+2*s::<&FE<'_,'_,'_>>()+2*s::<&PE<'_,'_,'_,'_>>()
 +s::<T<'_>>()+s::<&D<V>>()+s::<&D<E>>()+3*s::<u64>()+s::<&mut u64>()+s::<R<bool>>()+s::<bool>()+2*s::<R<()>>()+s::<Error>();
 let compare=2*s::<Option<u64>>()+2*s::<u64>()+s::<bool>()+s::<Error>()+s::<R<()>>();let query=2*s::<Error>()+2*s::<R<u64>>()+3*s::<u64>()+s::<bool>()+s::<Option<u64>>();
 let expected=[entry,step::<V,FV<'_,'_,'_>,PV<'_,'_,'_,'_>>(),step::<E,FE<'_,'_,'_>,PE<'_,'_,'_,'_>>(),item::<V,FV<'_,'_,'_>,PV<'_,'_,'_,'_>>(),item::<E,FE<'_,'_,'_>,PE<'_,'_,'_,'_>>(),compare,query];
 let actual=[super::frames::entry(),super::frames::vertex_step(),super::frames::edge_step(),super::frames::vertex_item(),super::frames::edge_item(),super::frames::compare(),super::frames::query()];assert_eq!(actual.map(|v|u128::from(v.unwrap())),expected);
 let parent:u128=expected.iter().sum();assert_eq!(u128::from(super::parent::compute().unwrap()),parent);let child=[crate::directed_endpoint_renumbering_control_cost().unwrap(),vertex_u64_property_control_cost().unwrap(),edge_u64_property_control_cost().unwrap()].into_iter().max().unwrap();let c=super::directed_u64_columns_renumbering_control_cost().unwrap();assert_eq!(u128::from(c),parent+u128::from(child));std::println!("09C Checker H={expected:?}; A={parent}; child={child}; C={c}");
}
#[test]fn strict_non_dominant_unknown_and_checked_overflow(){use super::arithmetic::{sum,maximum};assert_eq!(sum(&[(0,None)]),None);assert_eq!(sum(&[(2,Some(u64::MAX))]),None);assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);assert_eq!(maximum(&[Some(u64::MAX),None]),None);}