//! 真实阶段接缝；全部账后可失败工作由拥有式worker回收，外层统一收口。
use cosmos_foundation::{CancellationState,Error,ErrorCode,Result};
use cosmos_graph_checker::OwnedSourceTreeResult;
use cosmos_graph_schema::OwnedSourceTreeLayout;
use cosmos_index::U64KeySource;
use cosmos_memory::Building;
use cosmos_runtime::{ResourceLedger,BudgetedBuffer,LedgerSnapshot,LedgerState};
use super::{plan::{publish_plan,HostPlan},super::{plan::plan,produce::produce_owned,check::check_owned_frozen}};
#[path="stage_cost.rs"]mod cost;
struct K;
pub(super) type Outcome=(Result<OwnedSourceTreeResult<K>>,LedgerSnapshot,LedgerSnapshot);
pub(super) type FreezeOutcome=(Result<()>,LedgerSnapshot,LedgerSnapshot);

/// 沿完整发布计划增加本阶段逐父和；所有加减在建账前完成。
fn stage_plan(keys:&[u64],source:&U64KeySource<'_,K>,shortfall:u64)->Result<HostPlan>{
 let error=Error::new(ErrorCode::RepresentationCapacityExceeded);let planned=publish_plan(keys,source,shortfall);let plans=planned?;let(b,e,r,l)=plans;
 let mut checked=const{cost::parent()};let mut numeric=checked.ok_or(error);let added=numeric?;
 checked=e.checked_add(added);numeric=checked.ok_or(error);let control=numeric?;checked=r.checked_add(added);numeric=checked.ok_or(error);let reserved=numeric?;
 checked=l.checked_add(added);numeric=checked.ok_or(error);let limit=numeric?;let assembled=(b,control,reserved,limit);Ok(assembled)
}
/// 任何错误worker返回后已无owner，统一seal；成功finish后仅快照与包装。
fn cancel_host(keys:&[u64],state:&CancellationState,shortfall:u64,publication:bool,cancel_before:bool)->Result<Outcome>{
 let constructed=U64KeySource::<K>::new(keys);let source=constructed?;let source_ref=&source;
 let planned=stage_plan(keys,source_ref,shortfall);let plans=planned?;let(b,e,r,l)=plans;let created=ResourceLedger::new(b,e,r,l);let ledger=created?;let ledger_ref=&ledger;
 if cancel_before{state.request_cancel();}
 let result=if publication{publication_worker(source,ledger_ref,state)}else{before_marks_worker(source_ref,ledger_ref,state)};
 let before=ledger.snapshot();let result_ref=&result;match result_ref{Err(_)=>{let sealed=ledger.seal();sealed?;},Ok(_)=>{}}
 let after=ledger.snapshot();let assembled=(result,before,after);Ok(assembled)
}
/// final已freeze且temp真正退账后取消，scratch申请前的公开观察必须生效。
fn before_marks_worker(source:&U64KeySource<'_,K>,ledger:&ResourceLedger,state:&CancellationState)->Result<OwnedSourceTreeResult<K>>{
 let token=state.token();let n=source.len();let planned=plan(n);let layouts=planned?;let(temp,final_layout,scratch)=layouts;
 let produced=produce_owned(source,temp,final_layout,ledger,token);let owner=match produced{Ok(matched)=>matched,Err(note)=>{let error=note.original.error;return Err(error);}};state.request_cancel();
 let checked=check_owned_frozen(source,owner,scratch,ledger,token);
 match checked{Err(note)=>{let error=note.original.error;Err(error)},Ok(returned)=>{drop(returned);Err(Error::new(ErrorCode::InternalInvariantViolation))}}
}
/// 完整prepare消费后结束Source，再取消同状态；失败P回收后外层seal。
fn publication_worker(source:U64KeySource<'_,K>,ledger:&ResourceLedger,state:&CancellationState)->Result<OwnedSourceTreeResult<K>>{
 let token=state.token();let prepared=crate::prepare_owned_source_tree_result(&source,ledger,token);let prepared=prepared?;drop(source);state.request_cancel();
 let finished=prepared.finish_for_return(token);match finished{Err(failure)=>{let(error,returned)=failure;drop(returned);Err(error)},Ok(value)=>Ok(value)}
}
/// freeze故障是独立有限宿主：worker归还Building后才统一seal。
fn freeze_host(keys:&[u64],state:&CancellationState,shortfall:u64)->Result<FreezeOutcome>{
 let constructed=U64KeySource::<K>::new(keys);let source=constructed?;let source_ref=&source;let planned=stage_plan(keys,source_ref,shortfall);let plans=planned?;let(b,e,r,l)=plans;
 let created=ResourceLedger::new(b,e,r,l);let ledger=created?;let ledger_ref=&ledger;let result=freeze_worker(ledger_ref);let before=ledger.snapshot();let sealed=ledger.seal();sealed?;
 let after=ledger.snapshot();let assembled=(result,before,after);Ok(assembled)
}
fn freeze_worker(ledger:&ResourceLedger)->Result<()>{
 let requested=OwnedSourceTreeLayout::new(1);let layout=requested?;let allocation=layout.allocation_layout();let allocated=BudgetedBuffer::<u64,Building>::try_allocate(ledger,allocation);let mut building=allocated?;
 {let mut loan=building.loan();let loan_ref=&mut loan;let mut appended=loan_ref.append(1);appended?;appended=loan_ref.append(29);appended?;appended=loan_ref.append(0);appended?;appended=loan_ref.append(0);appended?;}
 let building_ref=&building;let original_words=building_ref.as_slice();let original=original_words.as_ptr();let frozen=building.freeze(5);
 match frozen{
  Err(failure)=>{let(error,returned)=failure;let returned_ref=&returned;let contents=returned_ref.as_slice();let restored=contents.as_ptr();let length=contents.len();
   if error!=Error::new(ErrorCode::InternalInvariantViolation)||restored!=original||length!=4{return Err(Error::new(ErrorCode::InternalInvariantViolation));}
   let mut at=0;while at<4{let found=contents.get(at);let expected=if at==1{29}else if at==0{1}else{0};let actual=match found{Some(value)=>*value,None=>return Err(Error::new(ErrorCode::InternalInvariantViolation))};if actual!=expected{return Err(Error::new(ErrorCode::InternalInvariantViolation));}at+=1;}
   drop(returned);Err(error)},
  Ok(returned)=>{drop(returned);Err(Error::new(ErrorCode::InternalInvariantViolation))}
 }
}
#[test]
fn real_final_before_marks_and_source_free_prepared_last_cancel_cleanup(){
 for publication in [false,true]{let state=CancellationState::new();let(result,before,after)=cancel_host(&[11,29,11],&state,0,publication,false).unwrap();
  assert_eq!(result.err(),Some(Error::new(ErrorCode::Cancelled)));assert_eq!(before.state,LedgerState::Open);assert_eq!(before.used,before.exit);assert_eq!(before.pending,0);
  assert_eq!(after.used,after.exit);assert_eq!(after.pending,0);assert_eq!(after.state,LedgerState::Sealed);assert_eq!(after.high_water,before.high_water);assert_eq!(after.high_water,after.borrowed+after.exit+192);
 }
}
#[test]
fn plan_produce_prepare_budget_and_precancel_errors_all_seal(){
 let keys:super::std::vec::Vec<u64>=(0..52).collect();
 for publication in [false,true]{for cancel in [false,true]{let state=CancellationState::new();let(result,before,after)=cancel_host(&keys,&state,if cancel{0}else{1},publication,cancel).unwrap();
  assert_eq!(result.err(),Some(Error::new(if cancel{ErrorCode::Cancelled}else{ErrorCode::BudgetExceeded})));
  assert_eq!(after.used,after.exit);assert_eq!(after.pending,0);assert_eq!(after.state,LedgerState::Sealed);assert_eq!(after.high_water,before.high_water);
  let dynamic=if cancel&&publication{0}else{1648};assert_eq!(after.high_water,after.borrowed+after.exit+dynamic);
 }}
}
#[test]
fn real_freeze_failure_restores_same_building_content_then_seals(){
 for shortfall in [0,41]{let state=CancellationState::new();let(result,before,after)=freeze_host(&[29],&state,shortfall).unwrap();
  assert_eq!(result,Err(Error::new(if shortfall==0{ErrorCode::InternalInvariantViolation}else{ErrorCode::BudgetExceeded})));
  assert_eq!(after.used,after.exit);assert_eq!(after.pending,0);assert_eq!(after.state,LedgerState::Sealed);assert_eq!(after.high_water,before.high_water);assert_eq!(after.high_water,after.borrowed+after.exit+if shortfall==0{32}else{0});
 }
}
