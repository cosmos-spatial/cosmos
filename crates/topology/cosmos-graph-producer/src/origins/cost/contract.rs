//! 独立u128逐真实父及全部直接子链，期望不调用生产聚合器生成。
extern crate std;
use cosmos_foundation::{CancellationToken as T,Error,Result as R};
use cosmos_graph_schema::{DirectedGraphSource as S,VertexKind as V,EdgeKind as E,OriginalSourceKind as O,VertexOriginsView as OV,EdgeOriginsView as OE,directed_origins_schema_control_cost,directed_topology_schema_control_cost};
use cosmos_index::{Domain as D,Position as X,PermutationView as M};
use cosmos_memory::LoanBuffer as L;
fn s<A>()->u128{core::mem::size_of::<A>() as u128}
fn three<K,A>()->[u128;3]{[
 s::<&D<K>>()+s::<&M<'_,'_,'_,'_,K>>()+s::<&A>()+s::<&D<O>>()+2*s::<&mut L<'_,u64>>()+4*s::<&mut u64>()+s::<&mut bool>()+s::<T<'_>>()+7*s::<u64>()+4*s::<usize>()+4*s::<bool>()+s::<R<u64>>()+s::<R<usize>>()+s::<R<()>>()+s::<R<bool>>()+s::<Error>(),
 s::<&D<K>>()+s::<&M<'_,'_,'_,'_,K>>()+s::<&A>()+s::<&mut L<'_,u64>>()+2*s::<&mut u64>()+s::<&mut bool>()+3*s::<u64>()+2*s::<R<X<'_,K>>>()+2*s::<X<'_,K>>()+s::<R<u64>>()+s::<bool>()+2*s::<R<()>>()+s::<Error>(),
 s::<&D<K>>()+s::<&M<'_,'_,'_,'_,K>>()+s::<&A>()+s::<&D<O>>()+2*s::<&mut L<'_,u64>>()+4*s::<&mut u64>()+s::<&mut bool>()+7*s::<u64>()+2*s::<R<X<'_,K>>>()+2*s::<X<'_,K>>()+s::<R<X<'_,O>>>()+s::<X<'_,O>>()+s::<R<u64>>()+s::<bool>()+2*s::<R<()>>()+s::<Error>()]}
#[test]fn origins_independent_u128_eight_parents_full_support_and_each_q(){
 let entry=2*s::<&S<'_>>()+s::<&M<'_,'_,'_,'_,V>>()+s::<&M<'_,'_,'_,'_,E>>()+s::<&OV<'_,'_,'_,'_>>()+s::<&OE<'_,'_,'_,'_>>()+s::<&D<O>>()+4*s::<&mut L<'_,u64>>()+s::<T<'_>>()+2*s::<&D<V>>()+2*s::<&D<E>>()+10*s::<u64>()+s::<R<u64>>()+s::<R<usize>>()+5*s::<usize>()+4*s::<&mut u64>()+s::<&mut bool>()+3*s::<bool>()+s::<R<bool>>()+2*s::<R<()>>()+s::<Error>();
 let v=three::<V,OV<'_,'_,'_,'_>>();let e=three::<E,OE<'_,'_,'_,'_>>();let query=2*s::<Error>()+2*s::<R<u64>>()+3*s::<u64>()+s::<bool>()+s::<Option<u64>>();let expected=[entry,v[0],v[1],v[2],e[0],e[1],e[2],query];
 assert_eq!(super::frames::frames().map(|h|u128::from(h.unwrap())),expected);let parent:u128=expected.iter().sum();assert_eq!(u128::from(super::parent::compute().unwrap()),parent);
 let rv=cosmos_index::permutation_read_support_costs::<V>().unwrap();let re=cosmos_index::permutation_read_support_costs::<E>().unwrap();let mv=u128::from(cosmos_index::permutation_to_old_control_cost::<V>().unwrap());let me=u128::from(cosmos_index::permutation_to_old_control_cost::<E>().unwrap());let mb=mv.max(me).max(u128::from(rv.check_domains)).max(u128::from(re.check_domains));let loan=cosmos_memory::loan_control_costs::<u64>().unwrap();let lb=u128::from(loan.len.max(loan.capacity).max(loan.append).max(loan.truncate));
 assert_eq!(super::support::mappings(),Some(mb as u64));assert_eq!(super::support::loans(),Some(lb as u64));let cs=u128::from(directed_origins_schema_control_cost().unwrap());let g=u128::from(directed_topology_schema_control_cost().unwrap());let c=u128::from(super::directed_origins_producer_control_cost().unwrap());assert_eq!(c,parent+cs.max(mb).max(lb));
 let mut step_peak=0_u128;for(h,m)in[(v,mv),(e,me)]{let head=h[1]+g.max(cs).max(m).max(u128::from(loan.append));let emit=h[2]+g.max(cs).max(m).max(u128::from(loan.append));let step=h[0]+g.max(u128::from(loan.len)).max(head).max(emit);step_peak=step_peak.max(step);assert!(head<=c&&emit<=c&&step<=c);}
 assert!(entry+g.max(cs).max(mb).max(lb).max(step_peak)<=c);assert!(query+cs.max(g)<=c);std::println!("09D Producer H={expected:?}; AB={parent}; MB={mb}; LB={lb}; CB={c}");
}
#[test]fn origins_strict_unknown_zero_unknown_and_overflow(){use super::arithmetic::{sum,maximum};let mut h=super::frames::frames();h[1]=None;assert_eq!(sum(&[(1,h[0]),(1,h[1])]),None);assert_eq!(sum(&[(0,None)]),None);assert_eq!(sum(&[(2,Some(u64::MAX))]),None);assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);assert_eq!(maximum(&[Some(u64::MAX),None]),None);assert_eq!(super::support::loan_quote(None),None);}
