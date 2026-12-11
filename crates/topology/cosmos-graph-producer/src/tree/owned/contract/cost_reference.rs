//! 复制阶段宿主各父独立u128参考，不以生产项表生成期望。
extern crate std;
use super::*;
use core::mem::size_of;
struct K;type S=Src<'static,K>;type View=V<'static,'static,'static,K>;
fn z<X>()->u128{size_of::<X>()as u128}
#[test]
fn independent_copy_stage_complete_frames_state_and_actual_quote(){
 let host=2*z::<&[u64]>()+z::<&State>()+z::<u64>()+z::<bool>()+z::<T<'_>>()+2*z::<R<()>>()+3*z::<Error>()+z::<R<S>>()+z::<S>()+14*z::<u64>()+3*z::<usize>()+z::<R<L0>>()+z::<L0>()+z::<R<L>>()+z::<L>()+2*z::<X>()+z::<R<u64>>()+2*z::<Option<u64>>()+z::<R<Ledger>>()+z::<Ledger>()+z::<&S>()+z::<&Ledger>()+z::<R<Counts>>()+2*z::<LedgerSnapshot>()+z::<Outcome>()+z::<R<Outcome>>();
 let worker=z::<&S>()+z::<L0>()+z::<X>()+z::<&Ledger>()+z::<&[u64]>()+z::<&State>()+z::<T<'_>>()+z::<R<F>>()+z::<F>()+z::<R<B>>()+z::<B>()+z::<&F>()+z::<&mut B>()+z::<R<Counts>>()+z::<R<Counts>>()+2*z::<Error>();
 let temp=z::<&S>()+z::<L0>()+z::<&Ledger>()+z::<T<'_>>()+z::<X>()+z::<R<B>>()+z::<B>()+z::<Loan>()+z::<&mut Loan>()+z::<R<()>>()+z::<usize>()+z::<FR>()+z::<F>()+z::<(Error,B)>()+z::<Error>()+z::<B>()+z::<R<F>>()+2*z::<Error>();
 let work=z::<&S>()+z::<&F>()+z::<&mut B>()+z::<&[u64]>()+z::<&State>()+z::<T<'_>>()+z::<u64>()+z::<R<L>>()+z::<L>()+4*z::<usize>()+z::<&[u64]>()+z::<R<View>>()+z::<View>()+2*z::<&View>()+z::<Loan>()+2*z::<&mut Loan>()+2*z::<R<bool>>()+4*z::<bool>()+2*z::<R<()>>()+z::<ErrorCode>()+z::<Counts>()+z::<R<Counts>>()+3*z::<Error>();
 let prefix=2*z::<&[u64]>()+3*z::<usize>()+2*z::<Option<&u64>>()+2*z::<&u64>()+2*z::<u64>()+3*z::<bool>()+z::<R<()>>()+2*z::<Error>();
 let drops=z::<F>()+2*z::<B>()+3*z::<()>()+z::<T<'_>>()+z::<bool>()+z::<R<()>>()+3*z::<Error>();let query=5*z::<Error>()+5*z::<R<u64>>()+11*z::<u64>()+2*z::<Option<u64>>()+z::<bool>();
 let expected=[host,worker,temp,work,prefix,drops,query];let actual=[super::host::<K>(),super::worker::<K>(),super::temp::<K>(),super::work::<K>(),super::prefix(),super::drops_observe(),super::query_combine()];
 for(i,(a,e))in actual.into_iter().zip(expected).enumerate(){assert_eq!(a.unwrap()as u128,e,"copy stage H[{i}]");}
 let a:u128=expected.into_iter().sum();assert_eq!(super::parent::<K>().unwrap()as u128,a);
 use core::{cell::UnsafeCell,sync::atomic::{AtomicBool,Ordering}};
 let state=z::<&State>()+z::<Option<&State>>()+z::<T<'_>>()+z::<&State>()+z::<&AtomicBool>()+z::<bool>()+z::<Ordering>()+z::<()>()+z::<&AtomicBool>()+z::<bool>()+z::<Ordering>()+z::<()>()+z::<&UnsafeCell<bool>>()+z::<*mut bool>()+z::<*mut bool>()+z::<*mut u8>()+z::<*mut u8>()+z::<u8>()+z::<Ordering>()+z::<()>()+z::<*mut u8>()+z::<u8>()+z::<()>();
 assert_eq!(super::state().unwrap()as u128,state);let schema=cosmos_graph_schema::owned_source_tree_schema_control_cost::<K>().unwrap()as u128;let producer=crate::owned_source_tree_producer_control_cost::<K>().unwrap()as u128;let entry=cosmos_runtime::resource_entry_control_cost::<u64>().unwrap()as u128;
 let quote=super::quote::<K>().unwrap();assert_eq!(quote as u128,a+schema.max(producer).max(entry).max(state));std::println!("07F copy_stage H={expected:?}; A={a}; state={state}; E_stage={quote}");
}
