//! 独立u128按合同逐槽计算，不以生产聚合器生成期望。
extern crate std;
use cosmos_foundation::{CancellationToken as T,Error,Result as R};
use cosmos_index::{Domain as D,Position as X,RelationView as Rel,relation_control_cost};
use crate::{DirectedGraphSource as S,OriginalSourceKind as O,VertexKind as V,EdgeKind as E,VertexOriginsView as OV,EdgeOriginsView as OE,directed_topology_schema_control_cost};
fn s<A>()->u128{core::mem::size_of::<A>() as u128}
fn six<K,A>()->[u128;6]{[
 s::<&S<'_>>()+s::<&D<O>>()+2*s::<&[u64]>()+s::<T<'_>>()+s::<&D<K>>()+s::<R<Rel<'_,'_,'_,'_,K,O>>>()+s::<Rel<'_,'_,'_,'_,K,O>>()+s::<A>()+s::<Error>()+s::<R<A>>(),
 s::<&A>()+s::<&Rel<'_,'_,'_,'_,K,O>>()+s::<u64>(),
 s::<&A>()+s::<&S<'_>>()+s::<&D<O>>()+s::<&D<K>>()+s::<&Rel<'_,'_,'_,'_,K,O>>()+s::<R<()>>(),
 s::<&A>()+s::<&Rel<'_,'_,'_,'_,K,O>>()+s::<R<u64>>(),
 s::<&A>()+s::<X<'_,K>>()+s::<&Rel<'_,'_,'_,'_,K,O>>()+s::<R<u64>>(),
 s::<&A>()+s::<X<'_,K>>()+s::<u64>()+s::<&Rel<'_,'_,'_,'_,K,O>>()+s::<R<X<'_,O>>>()]}
#[test]fn origins_independent_u128_thirteen_parents_and_each_q(){
 let v=six::<V,OV<'_,'_,'_,'_>>();let e=six::<E,OE<'_,'_,'_,'_>>();let query=2*s::<Error>()+2*s::<R<u64>>()+3*s::<u64>()+s::<bool>()+s::<Option<u64>>();
 let expected=[v[0],v[1],v[2],v[3],v[4],v[5],e[0],e[1],e[2],e[3],e[4],e[5],query];
 assert_eq!(super::frames::frames().map(|h|u128::from(h.unwrap())),expected);let parent:u128=expected.iter().sum();assert_eq!(u128::from(super::parent::complete_parent().unwrap()),parent);
 let g=u128::from(directed_topology_schema_control_cost().unwrap());let rv=u128::from(relation_control_cost::<V,O>().unwrap());let re=u128::from(relation_control_cost::<E,O>().unwrap());let child=g.max(rv).max(re);let c=u128::from(super::directed_origins_schema_control_cost().unwrap());assert_eq!(c,parent+child);
 for(h,r)in [(v,rv),(e,re)]{for i in 0..6{let q=h[i]+if i==0||i==2{g.max(r)}else{r};assert!(q<=c);}}
 assert!(query+child<=c);std::println!("09D Schema H={expected:?}; AS={parent}; G={g}; RV={rv}; RE={re}; CS={c}");
}
#[test]fn origins_strict_unknown_zero_unknown_and_overflow(){use crate::cost::arithmetic::{sum,maximum};let mut h=super::frames::frames();h[1]=None;assert_eq!(sum(&[(1,h[0]),(1,h[1])]),None);assert_eq!(sum(&[(0,None)]),None);assert_eq!(sum(&[(2,Some(u64::MAX))]),None);assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);assert_eq!(maximum(&[Some(u64::MAX),None]),None);}
