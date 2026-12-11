extern crate std;
use core::mem::size_of;
use cosmos_foundation::{CancellationState as CS,CancellationToken as T,Error,Result as R};
use cosmos_graph_schema::{DirectedGraphSource as S,VertexKind as V,EdgeKind as E,VertexU64PropertyView as FV,PartialVertexU64PropertyView as PV,EdgeU64PropertyView as FE,PartialEdgeU64PropertyView as PE};
use cosmos_index::{Domain as D,PermutationView as M,permutation_control_cost,u64_schema_support_costs,u8_bitmap_check_support_costs};
use cosmos_memory::{BufferLayout as X,Building,LoanBuffer as L,loan_control_costs};
use cosmos_runtime::{BudgetedBuffer as W,ResourceLedger as Ledger,LedgerSnapshot as Snapshot,two_buffer_control_cost,resource_entry_control_cost};
use super::{host::{Plan,Outcome},host_cost};
fn s<A>()->u128{size_of::<A>() as u128}
#[test]fn independent_u128_thirteen_hosts_complete_k_b_d_e(){
 let outer=10*s::<&[u64]>()+2*s::<&[u8]>()+s::<&CS>()+17*s::<u64>()+s::<T<'_>>()+s::<usize>()+s::<Option<u64>>()+s::<R<u64>>()+2*s::<Error>()+s::<R<Plan>>()+s::<Plan>()+2*s::<X<u64>>()+3*s::<X<u8>>()+s::<R<Ledger>>()+s::<Ledger>()+s::<&Ledger>()+2*s::<R<()>>()+2*s::<R<Outcome>>();
 let borrowed=10*s::<&[u64]>()+2*s::<&[u8]>()+2*s::<u64>()+s::<Option<u64>>()+2*s::<R<u64>>()+2*s::<Error>();
 let col64=s::<&[u64]>()+2*s::<usize>()+2*s::<u64>()+s::<Option<u64>>()+2*s::<R<u64>>()+2*s::<Error>();
 let col8=s::<&[u8]>()+2*s::<usize>()+2*s::<u64>()+s::<Option<u64>>()+2*s::<R<u64>>()+2*s::<Error>();
 let plan=4*s::<u64>()+s::<bool>()+s::<R<X<u64>>>()+2*s::<X<u64>>()+s::<R<X<u8>>>()+3*s::<X<u8>>()+s::<R<usize>>()+s::<usize>()+s::<Option<u64>>()+s::<R<u64>>()+s::<Plan>()+s::<R<Plan>>()+2*s::<Error>();
 let query=2*s::<Error>()+2*s::<R<u64>>()+3*s::<u64>()+s::<bool>()+s::<Option<u64>>();
 let run=2*s::<u64>()+10*s::<&[u64]>()+2*s::<&[u8]>()+2*s::<X<u64>>()+3*s::<X<u8>>()+s::<&Ledger>()+s::<T<'_>>()
 +2*s::<R<S<'_>>>()+2*s::<S<'_>>()+2*s::<&S<'_>>()
 +s::<R<FV<'_,'_,'_>>>()+s::<FV<'_,'_,'_>>()+s::<R<PV<'_,'_,'_,'_>>>()+s::<PV<'_,'_,'_,'_>>()
 +s::<R<FE<'_,'_,'_>>>()+s::<FE<'_,'_,'_>>()+s::<R<PE<'_,'_,'_,'_>>>()+s::<PE<'_,'_,'_,'_>>()
 +s::<&FV<'_,'_,'_>>()+s::<&PV<'_,'_,'_,'_>>()+s::<&FE<'_,'_,'_>>()+s::<&PE<'_,'_,'_,'_>>()
 +s::<R<W<'_,u64,Building>>>()+6*s::<W<'_,u64,Building>>()+s::<R<W<'_,u8,Building>>>()+3*s::<W<'_,u8,Building>>()+2*s::<R<()>>()+s::<Error>();
 let maps=2*s::<&S<'_>>()+2*s::<&[u64]>()+s::<&FV<'_,'_,'_>>()+s::<&PV<'_,'_,'_,'_>>()+s::<&FE<'_,'_,'_>>()+s::<&PE<'_,'_,'_,'_>>()
 +6*s::<&mut W<'_,u64,Building>>()+3*s::<&mut W<'_,u8,Building>>()+s::<T<'_>>()+2*s::<&D<V>>()+2*s::<&D<E>>()+2*s::<L<'_,u64>>()+2*s::<L<'_,u8>>()
 +s::<R<M<'_,'_,'_,'_,V>>>()+s::<M<'_,'_,'_,'_,V>>()+s::<R<M<'_,'_,'_,'_,E>>>()+s::<M<'_,'_,'_,'_,E>>()+s::<&M<'_,'_,'_,'_,V>>()+s::<&M<'_,'_,'_,'_,E>>()+2*s::<R<()>>()+s::<Error>();
 let columns=2*s::<&S<'_>>()+s::<&M<'_,'_,'_,'_,V>>()+s::<&M<'_,'_,'_,'_,E>>()+2*s::<&FV<'_,'_,'_>>()+2*s::<&PV<'_,'_,'_,'_>>()+2*s::<&FE<'_,'_,'_>>()+2*s::<&PE<'_,'_,'_,'_>>()
 +4*s::<&mut W<'_,u64,Building>>()+2*s::<&mut W<'_,u8,Building>>()+s::<T<'_>>()+4*s::<L<'_,u64>>()+2*s::<L<'_,u8>>()+4*s::<&[u64]>()+2*s::<&[u8]>()
 +s::<R<FV<'_,'_,'_>>>()+s::<FV<'_,'_,'_>>()+s::<R<PV<'_,'_,'_,'_>>>()+s::<PV<'_,'_,'_,'_>>()
 +s::<R<FE<'_,'_,'_>>>()+s::<FE<'_,'_,'_>>()+s::<R<PE<'_,'_,'_,'_>>>()+s::<PE<'_,'_,'_,'_>>()+3*s::<R<()>>()+s::<Error>();
 let finish=4*s::<R<()>>()+s::<&Ledger>()+s::<T<'_>>()+3*s::<Error>()+s::<Snapshot>()+s::<Outcome>()+s::<R<Outcome>>();
 let drop64=s::<W<'_,u64,Building>>()+s::<()>();let drop8=s::<W<'_,u8,Building>>()+s::<()>();let observe=s::<T<'_>>()+s::<bool>()+s::<Error>()+s::<R<()>>();
 let expected=[outer,borrowed,col64,col8,plan,query,run,maps,columns,finish,drop64,drop8,observe];assert_eq!(host_cost::frames().map(|v|u128::from(v.unwrap())),expected);let parent:u128=expected.iter().sum();assert_eq!(u128::from(host_cost::parent().unwrap()),parent);
 let qtoken=s::<&CS>()+s::<Option<&CS>>()+s::<T<'_>>();assert_eq!(u128::from(host_cost::q_token().unwrap()),qtoken);
 let a=u64_schema_support_costs::<V,E>().unwrap();let b=u8_bitmap_check_support_costs().unwrap();let l64=loan_control_costs::<u64>().unwrap();let l8=loan_control_costs::<u8>().unwrap();
 let k=[u128::from(a.two_buffer_cost_query),u128::from(b.bytes),u128::from(b.layout),u128::from(b.two_buffer_cost_query),u128::from(l64.slice),u128::from(l8.slice),qtoken,s::<usize>()].into_iter().max().unwrap();assert_eq!(u128::from(host_cost::k().unwrap()),k);
 let child=[cosmos_graph_producer::directed_u64_columns_producer_control_cost().unwrap(),cosmos_graph_checker::directed_u64_columns_renumbering_control_cost().unwrap(),permutation_control_cost::<V>().unwrap(),permutation_control_cost::<E>().unwrap(),two_buffer_control_cost::<u64>().unwrap(),two_buffer_control_cost::<u8>().unwrap(),resource_entry_control_cost::<u64>().unwrap(),resource_entry_control_cost::<u8>().unwrap(),k as u64].into_iter().max().unwrap();let e=host_cost::host_control_cost().unwrap();assert_eq!(u128::from(e),parent+u128::from(child));
 let planned=super::host::workspace_plan(4,4).unwrap();let (v,ed,bitmap,v8,e8)=planned;assert_eq!([v.allocation_bytes(),ed.allocation_bytes(),bitmap.allocation_bytes(),v8.allocation_bytes(),e8.allocation_bytes()],[32,32,1,4,4]);
 std::println!("09C十三宿主H={expected:?}; Ahost={parent}; Qtoken={qtoken}; Qsize8={}; K={k}; E={e}; sampleB={}; D=201",s::<usize>(),10*4*8+2*4+size_of::<CS>());
}
#[test]fn strict_unknown_zero_unknown_and_mul_add_overflow_and_layout_bound(){use super::arithmetic::{sum,maximum};assert_eq!(sum(&[(0,None)]),None);assert_eq!(sum(&[(2,Some(u64::MAX))]),None);assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);assert_eq!(maximum(&[Some(u64::MAX),None]),None);assert!(super::host::workspace_plan(u64::MAX,0).is_err());}