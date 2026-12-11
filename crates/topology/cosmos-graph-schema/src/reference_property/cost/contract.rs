//! 独立u128逐槽及各实际子链参考，不用生产聚合器生成期望。
extern crate std;
use cosmos_foundation::{CancellationToken as T,Error,Result as R};use cosmos_index::{Domain as D,Position as X};
use crate::{DirectedGraphSource as S,VertexKind as V,EdgeKind as E,EdgeVertexReferenceView as F,PartialVertexEdgeReferenceView as P};
fn s<A>()->u128{core::mem::size_of::<A>() as u128}
#[test]fn independent_u128_fifteen_parents_each_q_and_full_g(){
 let fc=s::<&S<'_>>()+s::<&[u64]>()+s::<T<'_>>()+s::<R<()>>()+s::<&D<E>>()+s::<&D<V>>()+2*s::<u64>()+s::<R<usize>>()+3*s::<usize>()+s::<&mut usize>()+2*s::<bool>()+s::<R<bool>>()+s::<F<'_,'_,'_>>()+s::<Error>()+s::<R<F<'_,'_,'_>>>();
 let pc=s::<&S<'_>>()+s::<&[u8]>()+s::<&[u64]>()+s::<T<'_>>()+s::<R<()>>()+s::<&D<V>>()+s::<&D<E>>()+2*s::<u64>()+s::<R<usize>>()+4*s::<usize>()+s::<&mut usize>()+2*s::<bool>()+s::<R<bool>>()+s::<P<'_,'_,'_,'_>>()+s::<Error>()+s::<R<P<'_,'_,'_,'_>>>();
 let fs=s::<&[u64]>()+2*s::<u64>()+5*s::<usize>()+s::<&mut usize>()+s::<T<'_>>()+s::<R<()>>()+4*s::<bool>()+s::<R<u64>>()+s::<Error>()+s::<R<bool>>();
 let ps=s::<&[u8]>()+fs+s::<R<u8>>()+s::<u8>();
 let pair=2*s::<&S<'_>>()+2*s::<&D<V>>()+2*s::<&D<E>>()+2*s::<*const D<V>>()+2*s::<*const D<E>>()+s::<bool>()+s::<Error>()+s::<R<()>>();
 let fcheck=s::<&F<'_,'_,'_>>()+2*s::<&S<'_>>()+s::<R<()>>();let pcheck=s::<&P<'_,'_,'_,'_>>()+2*s::<&S<'_>>()+s::<R<()>>();
 let flen=s::<&F<'_,'_,'_>>()+s::<&S<'_>>()+s::<&D<E>>()+s::<u64>();let plen=s::<&P<'_,'_,'_,'_>>()+s::<&S<'_>>()+s::<&D<V>>()+s::<u64>();
 let fr=s::<&F<'_,'_,'_>>()+s::<X<'_,E>>()+s::<&S<'_>>()+s::<&D<E>>()+s::<&D<V>>()+2*s::<R<u64>>()+2*s::<u64>()+s::<R<usize>>()+s::<usize>()+s::<Error>()+s::<R<X<'_,V>>>();
 let pr=s::<&P<'_,'_,'_,'_>>()+s::<X<'_,V>>()+s::<&S<'_>>()+s::<&D<V>>()+s::<&D<E>>()+2*s::<R<u64>>()+2*s::<u64>()+s::<R<usize>>()+s::<usize>()+s::<R<u8>>()+s::<u8>()+s::<R<X<'_,E>>>()+s::<X<'_,E>>()+s::<Option<X<'_,E>>>()+s::<Error>()+s::<R<Option<X<'_,E>>>>();
 let query=2*s::<R<u64>>()+s::<Option<u64>>()+2*s::<u64>()+2*s::<Error>();
 let presence=s::<&[u8]>()+s::<usize>()+s::<Option<&u8>>()+s::<&u8>()+s::<u8>()+s::<Error>()+s::<R<u8>>();
 let len8=s::<&[u8]>()+s::<usize>();let get8=s::<&[u8]>()+s::<usize>()+s::<Option<&u8>>();
 let expected=[fc,pc,fs,ps,pair,fcheck,pcheck,flen,plen,fr,pr,query,presence,len8,get8];
 use super::frames as h;let actual=[h::full_construct(),h::partial_construct(),h::full_scan(),h::partial_scan(),h::source_pair(),h::full_check_source(),h::partial_check_source(),h::full_len(),h::partial_len(),h::full_read(),h::partial_read(),h::query(),h::presence_read(),h::u8_len(),h::u8_get()];
 assert_eq!(actual.map(|x|u128::from(x.unwrap())),expected);let a:u128=expected.iter().sum();assert_eq!(u128::from(super::parent::compute().unwrap()),a);
 let g=u128::from(crate::directed_topology_schema_control_cost().unwrap());let c=u128::from(super::directed_reference_property_control_cost().unwrap());assert_eq!(c,a+g);
 let qp=presence+g.max(get8);let qfs=fs+g;let qps=ps+g.max(qp);let qs=pair+g;
 let q=[fc+g.max(qfs),pc+g.max(len8).max(qps),qfs,qps,qs,fcheck+qs,pcheck+qs,flen+g,plen+g,fr+g,pr+g.max(qp),query+g,qp,len8,get8];
 for peak in q{assert!(peak<=c);}std::println!("09E Schema H={expected:?}; AS={a}; G={g}; CS={c}; Q={q:?}");
}
#[test]fn unknown_non_dominant_zero_unknown_mul_add_overflow(){
 use crate::cost::arithmetic::{sum,maximum};
 assert_eq!(sum(&[(1,Some(1)),(1,None)]),None);assert_eq!(sum(&[(0,None)]),None);
 assert_eq!(sum(&[(2,Some(u64::MAX))]),None);assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);assert_eq!(maximum(&[Some(u64::MAX),None]),None);
}
