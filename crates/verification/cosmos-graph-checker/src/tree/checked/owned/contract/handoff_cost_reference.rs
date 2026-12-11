//! 独立按每个宿主/worker的参数、完整中转与返回展开，不读取生产项表。
extern crate std;
use super::*;use core::mem::size_of;
fn z<X>()->u128{size_of::<X>()as u128}
pub(super) fn independent_parent<K>()->u128{
 let joint_host=2*z::<&[u64]>()+z::<&State>()+z::<u64>()+z::<R<Src<'static,K>>>()+z::<Src<'static,K>>()+z::<&Src<'static,K>>()+z::<R<Ledger>>()+z::<Ledger>()+z::<&Ledger>()+z::<R<()>>()+z::<Snap>()+z::<R<()>>()+z::<Snap>()+z::<JV>()+z::<R<JV>>()+2*z::<Error>();
 let joint_worker=z::<&Src<'static,K>>()+z::<&[u64]>()+z::<&Ledger>()+z::<&State>()+z::<T<'_>>()+z::<R<F>>()+z::<F>()+z::<*const u64>()+z::<u64>()+z::<R<B8>>()+z::<B8>()+2*z::<&F>()+2*z::<&[u64]>()+z::<&mut B8>()+z::<R<()>>()+z::<Error>()+z::<Error>()+z::<CR<'_,K>>()+z::<(Error,F)>()+z::<Error>()+z::<F>()+z::<*const u64>()+4*z::<bool>()+z::<C<'_,'_,'_,K>>()+z::<R<()>>()+2*z::<Error>();
 let pending_host=2*z::<&[u64]>()+z::<&State>()+z::<u64>()+z::<bool>()+z::<R<Src<'static,K>>>()+z::<Src<'static,K>>()+z::<&Src<'static,K>>()+z::<R<Ledger>>()+z::<Ledger>()+z::<&Ledger>()+z::<R<PV<K>>>()+z::<&R<PV<K>>>()+z::<R<()>>()+z::<Snap>()+z::<PO<K>>()+z::<R<PO<K>>>()+2*z::<Error>();
 let pending_worker=z::<&Src<'static,K>>()+z::<&[u64]>()+z::<&Ledger>()+z::<&State>()+z::<bool>()+z::<T<'_>>()+z::<R<F>>()+z::<F>()+z::<u64>()+z::<R<B8>>()+z::<B8>()+z::<CR<'_,K>>()+z::<C<'_,'_,'_,K>>()+z::<C<'_,'_,'_,K>>()+z::<(Error,F)>()+z::<Error>()+z::<F>()+z::<PR<'_,K>>()+z::<P<'static,K>>()+z::<P<'static,K>>()+z::<(Error,C<'_,'_,'_,K>)>()+z::<Error>()+z::<C<'_,'_,'_,K>>()+z::<*const u64>()+z::<R<PendingCharge<'static>>>()+z::<PendingCharge<'static>>()+z::<Snap>()+z::<GF<K>>()+z::<G<K>>()+z::<PV<K>>()+z::<(Error,P<'static,K>)>()+z::<Error>()+z::<P<'static,K>>()+z::<*const u64>()+z::<Snap>()+6*z::<bool>()+z::<P<'static,K>>()+z::<GF<K>>()+z::<G<K>>()+z::<PV<K>>()+z::<(Error,P<'static,K>)>()+z::<Error>()+z::<P<'static,K>>()+z::<R<PV<K>>>()+z::<Error>()+2*z::<&RP>()+2*z::<&[u64]>()+2*z::<Error>();
 let drops=z::<F>()+z::<B8>()+z::<C<'_,'_,'_,K>>()+z::<P<'static,K>>()+z::<PendingCharge<'static>>()+5*z::<()>();
 let expected=[joint_host,joint_worker,pending_host,pending_worker,drops];let actual=[super::joint_host::<K>(),super::joint_worker::<K>(),super::pending_host::<K>(),super::pending_worker::<K>(),super::drops::<K>()];
 for(i,(a,e))in actual.into_iter().zip(expected).enumerate(){assert_eq!(a.unwrap()as u128,e,"joint/Pending H[{i}]");}
 let total=expected.into_iter().sum();assert_eq!(super::parent::<K>().unwrap()as u128,total);std::println!("07F joint/Pending H={expected:?}; A={total}");total
}
