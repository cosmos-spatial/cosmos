extern crate std;
use core::mem::size_of;
use cosmos_foundation::{CancellationToken as T,Error,Result as R};
use cosmos_graph_schema::{DirectedGraphSource as S,VertexKind as V,EdgeKind as E,directed_topology_schema_control_cost};
use cosmos_index::{Domain as D,Position as X,PermutationView as M,permutation_read_support_costs,permutation_to_old_control_cost};
use cosmos_memory::{LoanBuffer as L,loan_control_costs};
fn s<A>()->u128{size_of::<A>() as u128}
#[test] fn independent_u128_four_frames_support_and_all_q(){
 let common=s::<&S<'_>>()+s::<&D<V>>()+s::<&D<E>>()+s::<&M<'_,'_,'_,'_,V>>()+s::<&M<'_,'_,'_,'_,E>>()+2*s::<&mut L<'_,u64>>();
 let hb=common+s::<&D<V>>()+s::<&D<E>>()+s::<T<'_>>()+2*s::<R<()>>()+s::<u64>()+s::<R<usize>>()+3*s::<usize>()+2*s::<bool>()+s::<&mut usize>()+s::<R<bool>>()+s::<Error>();
 let hs=common+s::<T<'_>>()+6*s::<usize>()+s::<&mut usize>()+4*s::<bool>()+s::<R<()>>()+s::<R<bool>>()+s::<Error>();
 let hi=common+s::<usize>()+2*s::<R<u64>>()+3*s::<u64>()+2*s::<R<X<'_,E>>>()+2*s::<X<'_,E>>()+4*s::<R<X<'_,V>>>()+4*s::<X<'_,V>>()+2*s::<R<()>>()+s::<Error>();
 let hq=2*s::<Error>()+2*s::<R<u64>>()+s::<Option<u64>>()+3*s::<u64>()+s::<bool>();let expected=[hb,hs,hi,hq];
 assert_eq!([super::frames::build(),super::frames::step(),super::frames::item(),super::frames::query()].map(|v|u128::from(v.unwrap())),expected);
 let a: u128=expected.iter().sum();assert_eq!(u128::from(super::parent::compute().unwrap()),a);
 let v=permutation_read_support_costs::<V>().unwrap();let e=permutation_read_support_costs::<E>().unwrap();let eo=permutation_to_old_control_cost::<E>().unwrap();let l=loan_control_costs::<u64>().unwrap();
 let p=[v.check_domains,v.to_new,e.check_domains,eo].into_iter().max().unwrap();let lc=[l.len,l.capacity,l.truncate,l.append].into_iter().max().unwrap();let g=directed_topology_schema_control_cost().unwrap();
 assert_eq!(super::support::mappings(),Some(p));assert_eq!(super::support::loans(),Some(lc));
 let c=super::directed_renumbered_endpoints_producer_control_cost().unwrap();assert_eq!(u128::from(c),a+u128::from(g.max(p).max(lc)));
 let qi=hi+u128::from(g.max(p).max(l.append));let qs=hs+[u128::from(g),u128::from(l.len),qi].into_iter().max().unwrap();
 let qb=hb+[u128::from(g),u128::from(v.check_domains.max(e.check_domains)),u128::from(l.capacity),u128::from(l.truncate),qs].into_iter().max().unwrap();let qq=hq+u128::from(g);
 for q in [qi,qs,qb,qq]{assert!(q<=u128::from(c));}
 std::println!("09F生产H={expected:?}; A={a}; G={g}; P={p}; L={lc}; C={c}; Qitem={qi}; Qstep={qs}; Qbuild={qb}; Qquery={qq}");
}
#[test] fn strict_none_non_dominant_zero_and_arithmetic_overflows(){
 use super::arithmetic::{sum,maximum};assert_eq!(sum(&[(0,None)]),None);assert_eq!(sum(&[(2,Some(u64::MAX))]),None);assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);assert_eq!(maximum(&[Some(u64::MAX),None]),None);
 assert_eq!(super::support::loan_quote(None),None);let v=permutation_read_support_costs::<V>();let e=permutation_read_support_costs::<E>();
 assert_eq!(super::support::mapping_quote(None,e,Some(u64::MAX)),None);assert_eq!(super::support::mapping_quote(v,None,Some(u64::MAX)),None);assert_eq!(super::support::mapping_quote(v,e,None),None);
}
