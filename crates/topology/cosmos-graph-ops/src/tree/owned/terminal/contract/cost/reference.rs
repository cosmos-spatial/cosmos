//! 具名阶段宿主完整父，按批准绑定逐项计入，全部仅const。
use core::cell::Cell;
use cosmos_diagnostics::Site;
use cosmos_foundation::{CancellationState as State,CancellationToken as T,Error,Result as R};
use cosmos_index::U64KeySource as Src;
use cosmos_runtime::{ResourceLedger as LD,LedgerSnapshot as J,PendingCharge};
use cosmos_graph_checker::{PreparedOwnedSourceTree as P,OwnedSourceTreeResult as G};
use super::super::{kinds::StageKind,types::{StagePlan,StageObservation,BeforeObservation}};
use super::super::super::{types::{TreeEntryPlan as EP,TreeResources as TR,TreeShapeFacts as SF,TreePlanningProgress as PG},super::{plan::OwnedPlan as OP,failure::{TreeFailureNote as FN,TreeResult as N}},observation::{Trace,Expected}};


extern crate std;
struct K;
fn z<T>()->u128{core::mem::size_of::<T>()as u128}
fn wide(a:&[(u128,u128)])->u128{a.iter().try_fold(0_u128,|t,(k,v)|t.checked_add(k.checked_mul(*v)?)).unwrap()}
#[test]
fn complete_stage_cost_and_strict_sources(){
 let expected=[wide(&[(1,z::<&[u64]>()),(1,z::<&State>()),(1,z::<u64>()),(1,z::<PG>()),(1,z::<Option<&State>>()),(1,z::<&mut PG>()),(1,z::<N<(Src<'_,K>,u64)>>()),(2,z::<(Src<'_,K>,u64)>()),(1,z::<FN>()),(1,z::<Error>()),(1,z::<Src<'_,K>>()),(1,z::<u64>()),(1,z::<&Src<'_,K>>()),(1,z::<N<EP>>()),(2,z::<EP>()),(1,z::<FN>()),(1,z::<Error>()),(1,z::<OP>()),(1,z::<TR>()),(3,z::<u64>()),(5,z::<R<u64>>()),(10,z::<u64>()),(5,z::<Error>()),(1,z::<SF>()),(1,z::<StagePlan<'_,K>>()),(1,z::<R<StagePlan<'_,K>>>())]),
wide(&[(1,z::<Src<'_,K>>()),(1,z::<OP>()),(1,z::<&LD>()),(1,z::<&State>()),(1,z::<StageKind>()),(1,z::<&Src<'_,K>>()),(1,z::<T<'_>>()),(1,z::<N<P<'_,K>>>()),(1,z::<P<'_,K>>()),(2,z::<FN>()),(1,z::<bool>()),(1,z::<N<G<K>>>()),(1,z::<G<K>>()),(3,z::<Error>()),(2,z::<cosmos_foundation::ErrorCode>()),(5,z::<()>()),(1,z::<R<FN>>())]),
wide(&[(1,z::<&[u64]>()),(1,z::<&State>()),(1,z::<StageKind>()),(2,z::<u64>()),(1,z::<R<StagePlan<'_,K>>>()),(2,z::<StagePlan<'_,K>>()),(1,z::<Error>()),(1,z::<Src<'_,K>>()),(1,z::<OP>()),(1,z::<TR>()),(1,z::<SF>()),(5,z::<u64>()),(1,z::<R<LD>>()),(2,z::<LD>()),(1,z::<Error>()),(1,z::<&LD>()),(1,z::<R<FN>>()),(1,z::<FN>()),(1,z::<bool>()),(1,z::<u64>()),(2,z::<Option<PendingCharge<'_>>>()),(1,z::<R<PendingCharge<'_>>>()),(2,z::<PendingCharge<'_>>()),(5,z::<Error>()),(1,z::<Cell<Trace>>()),(1,z::<&Cell<Trace>>()),(1,z::<Expected>()),(1,z::<Trace>()),(3,z::<J>()),(1,z::<R<()>>()),(1,z::<()>()),(1,z::<StageObservation>()),(1,z::<R<StageObservation>>())]),
wide(&[(1,z::<&[u64]>()),(1,z::<&State>()),(1,z::<u64>()),(1,z::<PG>()),(1,z::<Option<&State>>()),(1,z::<&mut PG>()),(1,z::<N<(Src<'_,K>,u64)>>()),(2,z::<(Src<'_,K>,u64)>()),(1,z::<FN>()),(1,z::<Error>()),(1,z::<Src<'_,K>>()),(1,z::<u64>()),(1,z::<T<'_>>()),(1,z::<Site>()),(1,z::<N<()>>()),(1,z::<FN>()),(1,z::<cosmos_foundation::ErrorCode>()),(2,z::<Error>()),(1,z::<Cell<Trace>>()),(1,z::<&Cell<Trace>>()),(1,z::<Expected>()),(1,z::<Trace>()),(1,z::<BeforeObservation>()),(1,z::<R<BeforeObservation>>()),(3,z::<()>())]),
wide(&[(2,z::<R<u64>>()),(4,z::<u64>()),(1,z::<Option<u64>>()),(2,z::<Error>()),(1,z::<cosmos_foundation::ErrorCode>())]),
wide(&[(1,z::<&LD>()),(3,z::<Error>()),(1,z::<R<()>>())]),
wide(&[(3,z::<u64>()),(1,z::<Option<u64>>()),(1,z::<cosmos_foundation::ErrorCode>()),(1,z::<Error>()),(1,z::<R<u64>>())]),
wide(&[(3,z::<u64>()),(1,z::<Option<u64>>()),(1,z::<cosmos_foundation::ErrorCode>()),(1,z::<Error>()),(1,z::<R<u64>>())]),
wide(&[(1,z::<Src<'_,K>>()),(1,z::<()>())]),
wide(&[(1,z::<P<'_,K>>()),(1,z::<()>())]),
wide(&[(1,z::<G<K>>()),(1,z::<()>())])];
 let actual=[super::frames::plan::<K>(),super::frames::worker::<K>(),super::frames::host::<K>(),super::frames::before::<K>(),super::frames::query::<K>(),super::frames::seal::<K>(),super::frames::add::<K>(),super::frames::sub::<K>(),super::frames::drop_source::<K>(),super::frames::drop_prepared::<K>(),super::frames::drop_result::<K>()];
 for(i,(a,e))in actual.into_iter().zip(expected).enumerate(){assert_eq!(a.map(u128::from),Some(e),"阶段父{i}");}
 let finish=wide(&[(1,z::<&Cell<Trace>>()),(1,z::<Expected>()),(3,z::<Trace>()),(1,z::<super::super::super::observation::Phase>()),(2,z::<bool>())]);
 let all=expected.into_iter().try_fold(finish,|a,b|a.checked_add(b)).unwrap();assert_eq!(super::frames::all::<K>().map(u128::from),Some(all));
 let request=request_reference();assert_eq!(super::super::super::observation::cost::request().map(u128::from),Some(request));
 let added=all.checked_add(request).unwrap();assert_eq!(super::added::<K>().map(u128::from),Some(added));
 let test=super::super::super::cost::test::test_creation_control_cost::<K>().unwrap();
 assert_eq!(super::stage_control_query::<K>().unwrap().checked_sub(test).map(u128::from),Some(added));
 assert_eq!(super::require_stage_cover::<K>().checked_sub(const{super::super::super::cost::test::require_test_cover::<K>()}).map(u128::from),Some(added));
 std::println!("TREE_FINAL_STAGE A={all}; request={request}; E={}",super::stage_control_query::<K>().unwrap());
}
fn request_reference()->u128{
 use core::{cell::UnsafeCell,sync::atomic::{AtomicBool,Ordering}};
 let get=wide(&[(1,z::<&UnsafeCell<bool>>()),(1,z::<*const UnsafeCell<bool>>()),(1,z::<*const bool>()),(1,z::<*mut bool>())]);
 let cast=wide(&[(1,z::<*mut bool>()),(1,z::<*mut u8>())]);let intrinsic=wide(&[(1,z::<*mut u8>()),(1,z::<u8>()),(1,z::<()>() )]);
 let helper=wide(&[(1,z::<*mut u8>()),(1,z::<u8>()),(1,z::<Ordering>()),(1,z::<()>() )]);
 let store=wide(&[(1,z::<&AtomicBool>()),(1,z::<bool>()),(1,z::<Ordering>()),(1,z::<&UnsafeCell<bool>>()),(1,z::<*mut bool>()),(1,z::<*mut u8>()),(1,z::<u8>()),(1,z::<()>() )]);
 let request=wide(&[(1,z::<&State>()),(1,z::<&AtomicBool>()),(1,z::<bool>()),(1,z::<Ordering>()),(1,z::<()>() )]);
 request.checked_add(store).unwrap().checked_add(get.max(cast).max(helper.checked_add(intrinsic).unwrap())).unwrap()
}
