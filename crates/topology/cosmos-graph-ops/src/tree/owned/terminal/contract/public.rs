use super::{std,lifetime};
use cosmos_foundation::{CancellationState,Error,ErrorCode};
use cosmos_runtime::LedgerState;
/// 真实公共普通创建结束后，原Vec已结束；再clone/drop原句柄/读clone/释放/seal。
#[test]
fn public_result_independent_lifetime_plain(){
 let plan=lifetime::plan().unwrap();
 let result={let keys=std::vec![11_u64,29,11];let created=crate::create_owned_source_tree::<lifetime::LifetimeKind>(&keys);created.unwrap()};
 let outcome=lifetime::run(result,plan).unwrap();assert_eq!(outcome.read,Ok([11,29,11]));
 let snapshot=outcome.snapshot;assert_eq!(snapshot.state,LedgerState::Sealed);assert_eq!(snapshot.used,snapshot.exit);assert_eq!(snapshot.pending,0);
 assert_eq!(snapshot.borrowed,cosmos_graph_schema::OwnedSourceTreeLayout::new(3).unwrap().allocation_layout().allocation_bytes()+cosmos_memory::SharedControlLayout::<u64>::for_type().unwrap().allocation_bytes());
 assert_eq!(snapshot.high_water,snapshot.borrowed+snapshot.exit);assert_eq!(snapshot.reserved,snapshot.limit);assert_eq!(snapshot.limit,snapshot.high_water);
}
/// 同一公共取消版本，原Vec/State均已结束，结果保持独立拥有。
#[test]
fn public_result_independent_lifetime_with_state(){
 let plan=lifetime::plan().unwrap();
 let result={let keys=std::vec![11_u64,29,11];let state=CancellationState::new();let created=crate::create_owned_source_tree_with_cancellation::<lifetime::LifetimeKind>(&keys,&state);created.unwrap()};
 let outcome=lifetime::run(result,plan).unwrap();assert_eq!(outcome.read,Ok([11,29,11]));
 let snapshot=outcome.snapshot;assert_eq!(snapshot.state,LedgerState::Sealed);assert_eq!(snapshot.used,snapshot.exit);assert_eq!(snapshot.pending,0);
 assert_eq!(snapshot.borrowed,cosmos_graph_schema::OwnedSourceTreeLayout::new(3).unwrap().allocation_layout().allocation_bytes()+cosmos_memory::SharedControlLayout::<u64>::for_type().unwrap().allocation_bytes());
 assert_eq!(snapshot.high_water,snapshot.borrowed+snapshot.exit);assert_eq!(snapshot.reserved,snapshot.limit);assert_eq!(snapshot.limit,snapshot.high_water);
}
#[test]
fn public_empty_and_initial_cancellation(){
 let empty=crate::create_owned_source_tree::<()>(&[]).unwrap();assert_eq!(empty.reader().unwrap().source_count(),0);drop(empty);
 let state=CancellationState::new();state.request_cancel();
 assert_eq!(crate::create_owned_source_tree_with_cancellation::<()>(&[u64::MAX,0,u64::MAX],&state).err(),Some(Error::new(ErrorCode::Cancelled)));
}
