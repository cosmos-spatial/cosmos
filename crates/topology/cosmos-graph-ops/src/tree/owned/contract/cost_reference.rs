//! 发布宿主与State链的独立完整u128展开。
extern crate std;
use super::*;
use core::mem::size_of;
struct K;type S=Src<'static,K>;type PP=P<'static,K>;type GG=G<K>;type GF=GFR<'static,K>;
fn z<X>()->u128{size_of::<X>() as u128}
#[test]
fn independent_publish_host_plan_finish_state_and_quote(){
 let host=z::<&[u64]>()+z::<&State>()+z::<u64>()+z::<T<'_>>()+z::<R<()>>()+z::<R<S>>()+z::<S>()+z::<&S>()+z::<R<HostPlan>>()+z::<HostPlan>()
  +4*z::<u64>()+z::<R<Ledger>>()+z::<Ledger>()+z::<&Ledger>()+z::<R<PP>>()+z::<R<PublishOutcome<K>>>()+z::<R<PublishOutcome<K>>>()+2*z::<Error>();
 let plan=z::<&[u64]>()+z::<&S>()+z::<u64>()+z::<Error>()+3*z::<usize>()+z::<R<u64>>()+z::<Option<u64>>()
  +17*z::<u64>()+z::<R<OwnedPlan>>()+z::<OwnedPlan>()+z::<L0>()+z::<L>()+z::<X8>()+z::<&L0>()+z::<&L>()+z::<&X8>()
  +2*z::<X>()+2*z::<&X>()+z::<R<Xc<u64>>>()+z::<Xc<u64>>()+z::<&Xc<u64>>()+z::<bool>()+z::<HostPlan>()+z::<R<HostPlan>>()+2*z::<Error>();
 let finish=z::<R<PP>>()+z::<&Ledger>()+z::<T<'_>>()+z::<PP>()+z::<GF>()+z::<GG>()+z::<(Error,PP)>()+z::<Error>()+z::<PP>()+z::<Error>()
  +z::<R<GG>>()+z::<&R<GG>>()+z::<R<()>>()+z::<Snapshot>()+z::<PublishOutcome<K>>()+z::<R<PublishOutcome<K>>>()+2*z::<Error>();
 let observe=z::<T<'_>>()+z::<bool>()+z::<Error>()+z::<R<()>>()+2*z::<Error>();
 let drops=z::<S>()+z::<()>()+z::<PP>()+z::<()>();
 let query=2*z::<Error>()+3*z::<R<u64>>()+5*z::<u64>()+z::<Option<u64>>();
 let comb=6*z::<u64>()+z::<bool>()+z::<Option<u64>>()+2*z::<R<u64>>()+2*z::<Error>();
 let expected=[host,plan,finish,observe,drops,query,comb];let actual=[super::host::<K>(),super::plan::<K>(),super::finish::<K>(),super::observe(),super::drops::<K>(),super::query(),super::combine_frame()];
 for(i,(a,e))in actual.into_iter().zip(expected).enumerate(){assert_eq!(a.unwrap() as u128,e,"publish H[{i}]");}
 let parent:u128=expected.into_iter().sum();assert_eq!(super::parent::<K>().unwrap() as u128,parent);
 let token=z::<&State>()+z::<Option<&State>>()+z::<T<'_>>();
 let request=z::<&State>()+z::<&AtomicBool>()+z::<bool>()+z::<Ordering>()+z::<()>();
 let store=z::<&AtomicBool>()+z::<bool>()+z::<Ordering>()+z::<()>();
 let get=z::<&UnsafeCell<bool>>()+z::<*mut bool>();let cast=z::<*mut bool>()+z::<*mut u8>();
 let helper=z::<*mut u8>()+z::<u8>()+z::<Ordering>()+z::<()>();let intr=z::<*mut u8>()+z::<u8>()+z::<()>();
 let state=token+request+store+get+cast+helper+intr;assert_eq!(super::state_support().unwrap() as u128,state);
 let operation=crate::owned_source_tree_operation_control_cost::<K>().unwrap() as u128;let schema=cosmos_graph_schema::owned_source_tree_schema_control_cost::<K>().unwrap() as u128;let entry=cosmos_runtime::resource_entry_control_cost::<u64>().unwrap() as u128;
 let quote=super::publish_cost::<K>().unwrap();assert_eq!(quote as u128,parent+operation.max(schema).max(entry).max(state));
 std::println!("07F publish H={expected:?}; A={parent}; state={state}; E_publish={quote}");
}
#[test]
fn actual_host_strict_and_final_overflow(){
 assert_eq!(super::sum(&[(0,None)]),None);assert_eq!(super::sum(&[(2,Some(u64::MAX))]),None);assert_eq!(super::sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);
 assert_eq!(super::combine(1,2,3,u64::MAX,0),Err(Error::new(ErrorCode::RepresentationCapacityExceeded)));
}
