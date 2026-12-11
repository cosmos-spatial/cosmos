//! 每个阶段函数的独立u128参数/局部/完整返回展开，未读取计价项表。
use super::*;use core::mem::size_of;
fn z<X>()->u128{size_of::<X>()as u128}
#[test]
fn independent_stage_hosts_workers_and_retained_results(){
 let plan=z::<&[u64]>()+z::<&Src<'static,K>>()+z::<u64>()+z::<Error>()+z::<R<HostPlan>>()+z::<HostPlan>()+4*z::<u64>()+z::<Option<u64>>()+z::<R<u64>>()+4*z::<u64>()+z::<HostPlan>()+z::<R<HostPlan>>()+2*z::<Error>();
 let host=z::<&[u64]>()+z::<&State>()+z::<u64>()+2*z::<bool>()+z::<R<Src<'static,K>>>()+z::<Src<'static,K>>()+z::<&Src<'static,K>>()+z::<R<HostPlan>>()+z::<HostPlan>()+4*z::<u64>()+z::<R<Ledger>>()+z::<Ledger>()+z::<&Ledger>()+z::<R<G<K>>>()+z::<Snap>()+z::<&R<G<K>>>()+z::<R<()>>()+z::<Snap>()+z::<Outcome>()+z::<R<Outcome>>()+2*z::<Error>();
 let before=z::<&Src<'static,K>>()+z::<&Ledger>()+z::<&State>()+z::<T<'_>>()+z::<u64>()+z::<R<OwnedPlan>>()+z::<OwnedPlan>()+z::<L0>()+z::<L>()+z::<X8>()+z::<N<F>>()+2*z::<F>()+z::<N<C<'static,'static,'static,K>>>()+z::<Error>()+z::<C<'static,'static,'static,K>>()+z::<R<G<K>>>()+2*z::<Error>()+2*z::<Note>();
 let publication=z::<Src<'static,K>>()+z::<&Ledger>()+z::<&State>()+z::<T<'_>>()+z::<&Src<'static,K>>()+z::<R<P<'static,K>>>()+z::<P<'static,K>>()+z::<GF>()+z::<(Error,P<'static,K>)>()+z::<Error>()+z::<P<'static,K>>()+z::<G<K>>()+z::<R<G<K>>>()+2*z::<Error>();
 let freeze_host=z::<&[u64]>()+z::<&State>()+z::<u64>()+z::<R<Src<'static,K>>>()+z::<Src<'static,K>>()+z::<&Src<'static,K>>()+z::<R<HostPlan>>()+z::<HostPlan>()+4*z::<u64>()+z::<R<Ledger>>()+z::<Ledger>()+z::<&Ledger>()+z::<R<()>>()+z::<Snap>()+z::<R<()>>()+z::<Snap>()+z::<FreezeOutcome>()+z::<R<FreezeOutcome>>()+2*z::<Error>();
 let freeze_worker=z::<&Ledger>()+z::<R<L>>()+z::<L>()+z::<X>()+z::<R<B>>()+z::<B>()+z::<LoanBuffer<'static,u64>>()+z::<&mut LoanBuffer<'static,u64>>()+z::<R<()>>()+z::<*const u64>()+z::<FR>()+z::<(Error,B)>()+z::<Error>()+z::<B>()+2*z::<&[u64]>()+2*z::<&B>()+z::<*const u64>()+2*z::<usize>()+z::<Option<&u64>>()+z::<&u64>()+2*z::<u64>()+9*z::<bool>()+z::<F>()+z::<R<()>>()+2*z::<Error>();
 let drops=z::<Src<'static,K>>()+z::<C<'static,'static,'static,K>>()+z::<P<'static,K>>()+z::<B>()+z::<F>()+5*z::<()>();
 let expected=[plan,host,before,publication,freeze_host,freeze_worker,drops];let actual=[super::plan(),super::host(),super::before_marks(),super::publication(),super::freeze_host(),super::freeze_worker(),super::drops()];
 for(i,(a,e))in actual.into_iter().zip(expected).enumerate(){assert_eq!(a.unwrap()as u128,e,"ops stage H[{i}]");}let a:u128=expected.into_iter().sum();assert_eq!(super::parent().unwrap()as u128,a);
 let ordinary=super::super::super::cost::publish_cost::<K>().unwrap();super::super::super::std::println!("07F ops_stage H={expected:?}; A={a}; E_publish={ordinary}; E_stage={}",a+ordinary as u128);
 assert_eq!(super::sum(&[(0,None)]),None);assert_eq!(super::sum(&[(2,Some(u64::MAX))]),None);assert_eq!(super::sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);
}
