//! 手工最终块阶段逐父独立u128展开。
extern crate std;
use super::*;
use core::mem::size_of;
struct K;type S=Src<'static,K>;type View=V<'static,'static,'static,K>;
fn z<X>()->u128{size_of::<X>() as u128}
#[test]
fn independent_fixture_stage_frames_state_and_actual_quote(){
 let load=z::<&Ledger>()+z::<&[u64]>()+z::<Error>()+z::<usize>()+z::<Option<u64>>()+2*z::<R<u64>>()+z::<u64>()+z::<R<X>>()+z::<X>()
  +z::<R<B64>>()+z::<B64>()+z::<Loan>()+z::<usize>()+z::<Option<&u64>>()+z::<&u64>()+z::<u64>()+3*z::<R<()>>()+z::<FR>()+z::<F>()+z::<(Error,B64)>()+z::<Error>()+z::<B64>()+z::<R<F>>()+z::<bool>()+2*z::<Error>();
 let marks_layout=z::<u64>()+z::<Error>()+z::<R<L0>>()+z::<L0>()+z::<usize>()+3*z::<Option<u64>>()+3*z::<R<u64>>()+4*z::<u64>()+z::<bool>()+z::<R<usize>>()+z::<usize>()+z::<R<X8>>()+2*z::<Error>();
 let marks=z::<&Ledger>()+z::<u64>()+z::<R<X8>>()+z::<X8>()+z::<R<B8>>()+2*z::<Error>();
 let compare=2*z::<&[u64]>()+3*z::<usize>()+2*z::<Option<&u64>>()+2*z::<&u64>()+2*z::<u64>()+3*z::<bool>()+z::<R<()>>()+2*z::<Error>();
 let ledger=z::<&S>()+z::<&[u64]>()+z::<&State>()+z::<bool>()+2*z::<u64>()+z::<Error>()+18*z::<u64>()+3*z::<usize>()+2*z::<Option<u64>>()+z::<R<u64>>()
  +z::<R<X>>()+z::<X>()+z::<R<X8>>()+z::<X8>()+z::<R<XC>>()+z::<XC>()+2*z::<bool>()+z::<R<Ledger>>()+2*z::<Error>();
 let key_host=2*z::<&[u64]>()+z::<&State>()+z::<u64>()+z::<bool>()+z::<R<S>>()+z::<S>()+z::<&S>()+z::<R<Ledger>>()+z::<Ledger>()+z::<&Ledger>()+z::<R<Counts>>()
  +2*z::<Snap>()+z::<R<()>>()+z::<Outcome>()+z::<R<Outcome>>()+2*z::<Error>();
 let key_worker=z::<&S>()+z::<&[u64]>()+z::<&Ledger>()+z::<&State>()+z::<R<F>>()+z::<F>()+z::<u64>()+z::<R<B8>>()+z::<B8>()+z::<&F>()+2*z::<R<Counts>>()+2*z::<Error>();
 let key_work=z::<&S>()+z::<&F>()+z::<&State>()+z::<T<'_>>()+z::<&[u64]>()+z::<R<View>>()+z::<View>()+2*z::<&View>()+3*z::<usize>()+2*z::<&mut usize>()+2*z::<R<bool>>()+4*z::<bool>()+z::<ErrorCode>()+z::<Counts>()+z::<R<Counts>>()+3*z::<Error>();
 let drops=z::<F>()+2*z::<B64>()+z::<B8>()+4*z::<()>();let query=2*z::<Error>()+3*z::<R<u64>>()+6*z::<u64>()+z::<Option<u64>>();
 let comb=7*z::<u64>()+z::<bool>()+z::<Option<u64>>()+2*z::<R<u64>>()+2*z::<Error>();
 let handoffs=super::super::handoff_cost::independent_parent::<K>();
 let expected=[load,marks_layout,marks,compare,ledger,key_host,key_worker,key_work,handoffs,drops,query,comb];
 let actual=[super::load(),super::marks_layout(),super::marks(),super::compare(),super::ledger::<K>(),super::key_host::<K>(),super::key_worker::<K>(),super::key_work::<K>(),super::super::handoff_cost::parent::<K>(),super::drops(),super::query(),super::combine_frame()];
 for(i,(a,e))in actual.into_iter().zip(expected).enumerate(){assert_eq!(a.unwrap() as u128,e,"fixture/stage H[{i}]");}
 let a:u128=expected.into_iter().sum();assert_eq!(super::parent::<K>().unwrap() as u128,a);
 let state=z::<&State>()+z::<Option<&State>>()+z::<T<'_>>()+z::<&State>()+z::<&AtomicBool>()+z::<bool>()+z::<Ordering>()+z::<()>()
  +z::<&AtomicBool>()+z::<bool>()+z::<Ordering>()+z::<()>()+z::<&UnsafeCell<bool>>()+z::<*mut bool>()+z::<*mut bool>()+z::<*mut u8>()+z::<*mut u8>()+z::<u8>()+z::<Ordering>()+z::<()>()+z::<*mut u8>()+z::<u8>()+z::<()>();
 assert_eq!(super::state().unwrap() as u128,state);
 let schema=cosmos_graph_schema::owned_source_tree_schema_control_cost::<K>().unwrap()as u128;let checker=crate::owned_source_tree_checker_control_cost::<K>().unwrap()as u128;let result=crate::owned_source_tree_result_control_cost::<K>().unwrap()as u128;let entry=cosmos_runtime::resource_entry_control_cost::<u64>().unwrap()as u128;
 let quote=super::quote::<K>().unwrap();assert_eq!(quote as u128,a+schema.max(checker).max(result).max(entry).max(state));std::println!("07F fixture/stage H={expected:?}; A={a}; state={state}; E_stage={quote}");
}
#[test]
fn stage_strict_unknown_and_final_overflow(){assert_eq!(super::sum(&[(0,None)]),None);assert_eq!(super::sum(&[(2,Some(u64::MAX))]),None);assert_eq!(super::sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);assert_eq!(super::combine(0,0,0,0,u64::MAX,1),Err(Error::new(ErrorCode::RepresentationCapacityExceeded)));}
