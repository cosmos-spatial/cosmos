//! clone、双Reader取消宿主逐父独立u128参考。
extern crate std;
use super::*;use core::mem::size_of;
struct K;type GG=G<K>;type Reader=RR<'static,K>;type Node=NP<'static,'static,K>;type Kind=NK<'static,'static,K>;
fn z<X>()->u128{size_of::<X>()as u128}
#[test]
fn independent_shared_cancel_frames_and_actual_quote(){
 let host=z::<&GG>()+z::<&[u64]>()+z::<&State>()+z::<R<Plan>>()+z::<Plan>()+4*z::<u64>()+z::<R<Ledger>>()+z::<Ledger>()+z::<&Ledger>()+z::<R<()>>()+z::<Snap>()+z::<R<()>>()+z::<Snap>()+z::<Outcome>()+z::<R<Outcome>>()+2*z::<Error>();
 let plan=z::<&GG>()+z::<&[u64]>()+z::<&State>()+z::<Error>()+z::<R<Plan>>()+z::<Plan>()+4*z::<u64>()+z::<R<u64>>()+z::<u64>()+z::<Option<u64>>()+z::<R<u64>>()+3*z::<u64>()+z::<Plan>()+z::<R<Plan>>()+2*z::<Error>();
 let worker=z::<&GG>()+z::<&[u64]>()+z::<&State>()+z::<R<GG>>()+z::<GG>()+z::<&GG>()+z::<R<()>>()+z::<R<()>>()+2*z::<Error>();
 let readers=2*z::<&GG>()+z::<&[u64]>()+z::<&State>()+z::<T<'_>>()+2*z::<R<Reader>>()+2*z::<Reader>()+2*z::<&Reader>()+z::<R<Node>>()+z::<Node>()+z::<R<Kind>>()+z::<Kind>()+z::<R<Kind>>()+z::<R<Position<'static,K>>>()+z::<Position<'static,K>>()+z::<R<u64>>()+3*z::<ErrorCode>()+3*z::<Error>()+3*z::<usize>()+2*z::<&mut usize>()+2*z::<R<bool>>()+8*z::<bool>()+z::<&Kind>()+z::<R<()>>()+2*z::<Error>();
 let drop=z::<GG>()+z::<()>();let query=z::<Error>()+z::<R<u64>>()+z::<u64>()+z::<Option<u64>>()+z::<u64>()+z::<R<u64>>()+z::<R<u64>>()+2*z::<Error>();
 let combine=2*z::<u64>()+z::<Error>()+z::<Option<u64>>()+z::<R<u64>>()+z::<R<u64>>()+2*z::<Error>();
 let expected=[host,plan,worker,readers,drop,query,combine];let actual=[super::host::<K>(),super::plan::<K>(),super::worker::<K>(),super::readers::<K>(),super::drops::<K>(),super::query(),super::combine_frame()];
 for(i,(a,e))in actual.into_iter().zip(expected).enumerate(){assert_eq!(a.unwrap()as u128,e,"read cancel H[{i}]");}let a:u128=expected.into_iter().sum();assert_eq!(super::parent::<K>().unwrap()as u128,a);
 let ordinary=super::super::super::cost::read_cost::<K>().unwrap();let quote=super::quote::<K>().unwrap();assert_eq!(quote as u128,a+ordinary as u128);std::println!("07F read_cancel H={expected:?}; A={a}; ordinary={ordinary}; E={quote}");
 assert_eq!(super::sum(&[(0,None)]),None);assert_eq!(super::sum(&[(2,Some(u64::MAX))]),None);assert_eq!(super::sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);assert_eq!(super::combine(u64::MAX,1),Err(Error::new(ErrorCode::RepresentationCapacityExceeded)));
}
