//! 完整受控发布宿主外的有限断言驱动。
use super::{std,host::publish_host,plan::publish_plan};
use cosmos_foundation::{CancellationState,Error,ErrorCode};
use cosmos_graph_checker::OwnedSourceTreeNodeKind;
use cosmos_graph_schema::{OwnedSourceTreeLayout,SourceTreeLayout};
use cosmos_index::U64KeySource;
use cosmos_memory::SharedControlLayout;
use cosmos_runtime::{ResourceLedger,LedgerState};
struct K;

#[test]
fn publish_empty_small_and_256_boundaries_preserve_every_original_occurrence(){
 let inputs=std::vec![std::vec![],std::vec![u64::MAX],std::vec![0,u64::MAX],std::vec![11,29,11],
  (0..52).map(|i|if i%3==0{u64::MAX}else{i%7}).collect(),(0..257).map(|i|if i%3==0{0}else{i%11}).collect()];
 for keys in inputs{
  let state=CancellationState::new();let (result,snapshot)=publish_host::<K>(&keys,&state,0).unwrap();let result=result.unwrap();
  let source=U64KeySource::<K>::new(&keys).unwrap();let (b,e,_,l)=publish_plan(&keys,&source,0).unwrap();
  let dt=SourceTreeLayout::new(keys.len() as u64).unwrap().allocation_layout().allocation_bytes();
  let df=OwnedSourceTreeLayout::new(keys.len() as u64).unwrap().allocation_layout().allocation_bytes();
  let dc=SharedControlLayout::<u64>::for_type().unwrap().allocation_bytes();
  assert_eq!(snapshot.state,LedgerState::ClosedWithResult);assert_eq!(snapshot.borrowed,b);assert_eq!(snapshot.exit,e);
  assert_eq!(snapshot.used,e+df+dc);assert_eq!(snapshot.pending,0);assert_eq!(snapshot.high_water,l);
  let reader=result.reader().unwrap();assert_eq!(reader.source_count(),keys.len() as u64);
  for(i,&expected)in keys.iter().enumerate(){let position=reader.source_position(i as u64).unwrap();assert_eq!(reader.read_source(position).unwrap(),expected);}
  let mut leaves=0;let mut branches=0;
  for i in 0..reader.node_count().unwrap(){match reader.read_node(reader.node_position(i).unwrap()).unwrap(){
   OwnedSourceTreeNodeKind::Leaf{source}=>{assert_eq!(reader.read_source(source).unwrap(),keys[source.index() as usize]);leaves+=1;}
   OwnedSourceTreeNodeKind::Branch{left,right}=>{assert_ne!(left.index(),right.index());assert!(left.index()>i&&right.index()>i);branches+=1;}
  }}
  assert_eq!(leaves,keys.len());assert_eq!(branches,keys.len().saturating_sub(1));
  std::println!("07F publish n={} B={b} E={e} Dt={dt} Df={df} Dc={dc} U={} H={} L={l}",keys.len(),snapshot.used,snapshot.high_water);
 }
}

#[test]
fn exact_budget_shortfalls_cleanup_and_do_not_mislabel_dominant_stage(){
 for keys in [std::vec![],(0..52_u64).collect()]{
  let state=CancellationState::new();let (result,snapshot)=publish_host::<K>(&keys,&state,1).unwrap();
  assert_eq!(result.err(),Some(Error::new(ErrorCode::BudgetExceeded)));assert_eq!(snapshot.state,LedgerState::Sealed);
  assert_eq!(snapshot.used,snapshot.exit);assert_eq!(snapshot.pending,0);
  let dt=SourceTreeLayout::new(keys.len() as u64).unwrap().allocation_layout().allocation_bytes();
  let df=OwnedSourceTreeLayout::new(keys.len() as u64).unwrap().allocation_layout().allocation_bytes();
  let live_at_failure=if keys.is_empty(){df}else{dt};
  assert_eq!(snapshot.high_water,snapshot.borrowed+snapshot.exit+live_at_failure);
  std::println!("07F shortfall n={} failure_stage={} U={} H={}",keys.len(),if keys.is_empty(){"control_lock"}else{"final_with_temp"},snapshot.used,snapshot.high_water);
 }
 let state=CancellationState::new();assert_eq!(publish_host::<K>(&[],&state,u64::MAX).err(),Some(Error::new(ErrorCode::RepresentationCapacityExceeded)));
 state.request_cancel();assert_eq!(publish_host::<K>(&[],&state,u64::MAX).err(),Some(Error::new(ErrorCode::Cancelled)));
}

#[test]
fn direct_worker_precancel_wins_insufficient_dynamic_budget_without_changing_uph(){
 let keys=[1_u64,2,1];let source=U64KeySource::<K>::new(&keys).unwrap();let state=CancellationState::new();state.request_cancel();
 let (borrowed,control,_,_)=publish_plan(&keys,&source,0).unwrap();let reserved=borrowed+control;
 let ledger=ResourceLedger::new(borrowed,control,reserved,reserved).unwrap();let before=ledger.snapshot();
 let result=crate::prepare_owned_source_tree_result(&source,&ledger,state.token());
 assert_eq!(result.err(),Some(Error::new(ErrorCode::Cancelled)));assert_eq!(ledger.snapshot(),before);
 ledger.seal().unwrap();assert_eq!(ledger.snapshot().state,LedgerState::Sealed);
}
