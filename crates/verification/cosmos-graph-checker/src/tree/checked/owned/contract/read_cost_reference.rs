//! 发布后读取新调用的独立逐父u128对照。
extern crate std;
use super::*;
use core::mem::size_of;
struct K;type GG=G<K>;type Reader=RR<'static,K>;type Node=NP<'static,'static,K>;type Kind=NK<'static,'static,K>;type Pos=Position<'static,K>;
fn z<X>()->u128{size_of::<X>() as u128}
#[test]
fn independent_read_host_all_frames_state_and_real_children(){
 let host=z::<&GG>()+z::<&[u64]>()+z::<&State>()+z::<u64>()+z::<T<'_>>()+z::<R<()>>()+z::<R<Plan>>()+z::<Plan>()+4*z::<u64>()
  +z::<R<Ledger>>()+z::<Ledger>()+z::<&Ledger>()+z::<R<Counts>>()+2*z::<R<Outcome>>()+2*z::<Error>();
 let plan=z::<&GG>()+z::<&[u64]>()+z::<&State>()+z::<u64>()+z::<&SharedBuffer<u64>>()+2*z::<u64>()+4*z::<usize>()
  +2*z::<Option<u64>>()+z::<R<u64>>()+12*z::<u64>()+z::<Plan>()+z::<R<Plan>>()+3*z::<Error>();
 let worker=z::<&GG>()+z::<&[u64]>()+z::<T<'_>>()+z::<R<GG>>()+z::<GG>()+z::<&GG>()+z::<R<Counts>>()+z::<R<Counts>>()+2*z::<Error>();
 let readers=2*z::<&GG>()+z::<&[u64]>()+z::<T<'_>>()+2*z::<R<Reader>>()+2*z::<Reader>()+2*z::<&Reader>()+2*z::<R<()>>()+2*z::<R<Counts>>()+2*z::<Error>();
 let identity=2*z::<&Reader>()+z::<R<usize>>()+z::<usize>()+z::<bool>()+z::<R<Node>>()+z::<Node>()+z::<R<Kind>>()
  +z::<R<Pos>>()+z::<Pos>()+z::<R<u64>>()+2*z::<ErrorCode>()+2*z::<bool>()+2*z::<Error>()+z::<R<()>>()+2*z::<Error>();
 let sources=z::<&Reader>()+z::<&[u64]>()+z::<T<'_>>()+z::<u64>()+z::<usize>()+z::<Option<u64>>()+z::<u64>()+z::<u64>()+z::<bool>()
  +z::<usize>()+z::<&mut usize>()+z::<R<bool>>()+z::<bool>()+z::<R<()>>()+2*z::<Error>();
 let source_step=z::<&Reader>()+z::<&[u64]>()+z::<&mut usize>()+z::<T<'_>>()+z::<R<()>>()+5*z::<usize>()+5*z::<bool>()
  +z::<Option<u64>>()+2*z::<u64>()+z::<R<Pos>>()+z::<Pos>()+z::<R<u64>>()+z::<u64>()+z::<Option<&u64>>()+z::<&u64>()+z::<u64>()+z::<R<bool>>()+2*z::<Error>();
 let nodes=z::<&Reader>()+z::<&[u64]>()+z::<T<'_>>()+z::<R<usize>>()+2*z::<usize>()+2*z::<u64>()+z::<&mut usize>()+2*z::<&mut u64>()+z::<R<bool>>()+z::<bool>()+z::<Counts>()+z::<R<Counts>>()+2*z::<Error>();
 let node_step=z::<&Reader>()+z::<&[u64]>()+z::<usize>()+z::<&mut usize>()+2*z::<&mut u64>()+z::<T<'_>>()+z::<R<()>>()+4*z::<usize>()+4*z::<bool>()
  +z::<R<Node>>()+z::<Node>()+z::<R<Kind>>()+z::<Kind>()+z::<Pos>()+z::<R<()>>()+2*z::<Node>()+2*z::<usize>()+z::<bool>()+z::<R<bool>>()+2*z::<Error>();
 let leaf=z::<&Reader>()+z::<&[u64]>()+z::<Pos>()+z::<u64>()+z::<R<u64>>()+z::<u64>()+z::<Option<usize>>()+2*z::<usize>()+z::<Option<&u64>>()+z::<&u64>()+z::<u64>()+z::<bool>()+z::<R<()>>()+2*z::<Error>();
 let drop=z::<GG>()+z::<()>();
 let finish=z::<R<Counts>>()+z::<&Ledger>()+z::<T<'_>>()+2*z::<R<()>>()+2*z::<Error>()+z::<Counts>()+z::<R<Counts>>()+z::<Snapshot>()+z::<Outcome>()+z::<R<Outcome>>()+2*z::<Error>();
 let observe=z::<T<'_>>()+z::<bool>()+z::<Error>()+z::<R<()>>()+2*z::<Error>();
 let query=2*z::<Error>()+3*z::<R<u64>>()+5*z::<u64>()+z::<Option<u64>>();
 let combine=6*z::<u64>()+z::<bool>()+z::<Option<u64>>()+2*z::<R<u64>>()+2*z::<Error>();
 let expected=[host,plan,worker,readers,identity,sources,source_step,nodes,node_step,leaf,drop,finish,observe,query,combine];
 let actual=[super::host::<K>(),super::plan::<K>(),super::worker::<K>(),super::readers::<K>(),super::identity::<K>(),super::sources::<K>(),super::source_step::<K>(),super::nodes::<K>(),super::node_step::<K>(),super::leaf::<K>(),super::drop_shared::<K>(),super::finish(),super::observe(),super::query(),super::combine_frame()];
 for(i,(a,e))in actual.into_iter().zip(expected).enumerate(){assert_eq!(a.unwrap() as u128,e,"read host H[{i}]");}
 let a:u128=expected.into_iter().sum();assert_eq!(super::parent::<K>().unwrap() as u128,a);
 let token=z::<&State>()+z::<Option<&State>>()+z::<T<'_>>();let request=z::<&State>()+z::<&AtomicBool>()+z::<bool>()+z::<Ordering>()+z::<()>();
 let store=z::<&AtomicBool>()+z::<bool>()+z::<Ordering>()+z::<()>();let get=z::<&UnsafeCell<bool>>()+z::<*mut bool>();let cast=z::<*mut bool>()+z::<*mut u8>();
 let helper=z::<*mut u8>()+z::<u8>()+z::<Ordering>()+z::<()>();let intr=z::<*mut u8>()+z::<u8>()+z::<()>();let state=token+request+store+get+cast+helper+intr;
 assert_eq!(super::state_support().unwrap() as u128,state);
 let read=crate::owned_source_tree_read_control_cost::<K>().unwrap() as u128;let result=crate::owned_source_tree_result_control_cost::<K>().unwrap() as u128;let entry=cosmos_runtime::resource_entry_control_cost::<u64>().unwrap() as u128;
 let quote=super::read_cost::<K>().unwrap();assert_eq!(quote as u128,a+read.max(result).max(entry).max(state));
 std::println!("07F read_host H={expected:?}; A={a}; state={state}; E_read={quote}");
}
#[test]
fn actual_read_host_strict_unknown_and_final_overflow(){
 assert_eq!(super::sum(&[(0,None)]),None);assert_eq!(super::sum(&[(2,Some(u64::MAX))]),None);assert_eq!(super::sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);
 assert_eq!(super::combine(1,2,3,u64::MAX,0),Err(Error::new(ErrorCode::RepresentationCapacityExceeded)));
}
