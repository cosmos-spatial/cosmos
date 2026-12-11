extern crate std;
use core::mem::size_of;
use cosmos_foundation::{CancellationToken as T,Error,Result as R};
use cosmos_graph_schema::{DirectedGraphSource as S,VertexKind as V,EdgeKind as E,VertexU64PropertyView as FV,PartialVertexU64PropertyView as PV,EdgeU64PropertyView as FE,PartialEdgeU64PropertyView as PE,vertex_u64_property_control_cost,edge_u64_property_control_cost};
use cosmos_index::{Domain as D,Position as X,PermutationView as M};
fn s<A>()->u128{size_of::<A>() as u128}use cosmos_memory::{LoanBuffer as L,loan_control_costs};
use cosmos_index::{permutation_read_support_costs,permutation_to_old_control_cost};
fn step<K,F,P>()->u128{s::<&D<K>>()+s::<&M<'_,'_,'_,'_,K>>()+s::<&F>()+s::<&P>()+2*s::<&mut L<'_,u64>>()+s::<&mut L<'_,u8>>()+6*s::<usize>()+s::<&mut usize>()+s::<T<'_>>()+4*s::<bool>()+s::<R<()>>()+s::<R<bool>>()+s::<Error>()}
fn emit<K,F,P>()->u128{s::<&D<K>>()+s::<&M<'_,'_,'_,'_,K>>()+s::<&F>()+s::<&P>()+2*s::<&mut L<'_,u64>>()+s::<&mut L<'_,u8>>()+s::<usize>()+2*s::<R<u64>>()+4*s::<u64>()+2*s::<R<X<'_,K>>>()+2*s::<X<'_,K>>()+s::<R<Option<u64>>>()+s::<Option<u64>>()+s::<u8>()+2*s::<R<()>>()+s::<Error>()}
#[test]fn independent_u128_six_complete_parents_and_all_real_children(){
 let entry=2*s::<&S<'_>>()+s::<&M<'_,'_,'_,'_,V>>()+s::<&M<'_,'_,'_,'_,E>>()+s::<&FV<'_,'_,'_>>()+s::<&PV<'_,'_,'_,'_>>()+s::<&FE<'_,'_,'_>>()+s::<&PE<'_,'_,'_,'_>>()
 +4*s::<&mut L<'_,u64>>()+2*s::<&mut L<'_,u8>>()+s::<T<'_>>()+2*s::<&D<V>>()+2*s::<&D<E>>()+2*s::<u64>()+s::<R<usize>>()+4*s::<usize>()+s::<&mut usize>()+2*s::<bool>()+s::<R<bool>>()+2*s::<R<()>>()+s::<Error>();
 let query=2*s::<Error>()+2*s::<R<u64>>()+3*s::<u64>()+s::<bool>()+s::<Option<u64>>();
 let expected=[entry,step::<V,FV<'_,'_,'_>,PV<'_,'_,'_,'_>>(),step::<E,FE<'_,'_,'_>,PE<'_,'_,'_,'_>>(),emit::<V,FV<'_,'_,'_>,PV<'_,'_,'_,'_>>(),emit::<E,FE<'_,'_,'_>,PE<'_,'_,'_,'_>>(),query];
 let actual=[super::frames::entry(),super::frames::vertex_step(),super::frames::edge_step(),super::frames::vertex_emit(),super::frames::edge_emit(),super::frames::query()];assert_eq!(actual.map(|v|u128::from(v.unwrap())),expected);
 let parent: u128=expected.iter().sum();assert_eq!(u128::from(super::parent::compute().unwrap()),parent);
 let v=permutation_read_support_costs::<V>().unwrap();let e=permutation_read_support_costs::<E>().unwrap();let mapping=[v.check_domains,e.check_domains,permutation_to_old_control_cost::<V>().unwrap(),permutation_to_old_control_cost::<E>().unwrap()].into_iter().max().unwrap();
 let a=loan_control_costs::<u64>().unwrap();let b=loan_control_costs::<u8>().unwrap();let loan=[a.len,a.capacity,a.truncate,a.append,b.len,b.capacity,b.truncate,b.append].into_iter().max().unwrap();
 assert_eq!(super::support::mappings(),Some(mapping));assert_eq!(super::support::loans(),Some(loan));
 let child=[vertex_u64_property_control_cost().unwrap(),edge_u64_property_control_cost().unwrap(),mapping,loan].into_iter().max().unwrap();let c=super::directed_u64_columns_producer_control_cost().unwrap();assert_eq!(u128::from(c),parent+u128::from(child));std::println!("09C Producer H={expected:?}; A={parent}; MB={mapping}; LB={loan}; C={c}");
}
#[test]fn strict_unknown_non_dominant_zero_times_unknown_and_overflow(){
 use super::arithmetic::{sum,maximum};assert_eq!(sum(&[(0,None)]),None);assert_eq!(sum(&[(2,Some(u64::MAX))]),None);assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);assert_eq!(maximum(&[Some(u64::MAX),None]),None);
 assert_eq!(super::support::loan_quote(None,loan_control_costs::<u8>()),None);assert_eq!(super::support::loan_quote(loan_control_costs::<u64>(),None),None);
}