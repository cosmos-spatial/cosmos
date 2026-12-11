//! 同一最终块联合检查后的末取消与原错优先；账后失败统一清理封账。
use cosmos_foundation::{CancellationState,Error,ErrorCode,Result};
use cosmos_index::U64KeySource;
use cosmos_runtime::{ResourceLedger,LedgerSnapshot,LedgerState};
use super::{K,fixture::{ledger,load,marks}};
use super::super::{finish_check,handoff_checked};
use super::super::super::verify::verify_owned_frozen;
pub(super) type Outcome=(Result<()>,LedgerSnapshot,LedgerSnapshot);

/// load/marks/verify/handoff全部在worker中；错误owner比较后真实drop。
/// 末取消只发生在本次联合检查返回后，已有CandidateRejected保持优先。
fn worker(source:&U64KeySource<'_,K>,words:&[u64],ledger:&ResourceLedger,state:&CancellationState)->Result<()>{
 let token=state.token();let loaded=load(ledger,words);let owner=loaded?;
 let owner_ref=&owner;let original_words=owner_ref.as_slice();let original=original_words.as_ptr();let n=source.len();let allocated=marks(ledger,n);let mut scratch=allocated?;
 let verified=verify_owned_frozen(source,owner_ref,&mut scratch,token);
 let expected=match verified{Ok(())=>Error::new(ErrorCode::Cancelled),Err(error)=>error};
 let finished=match verified{
  Ok(())=>{drop(scratch);state.request_cancel();handoff_checked(source,owner,token)},
  Err(_)=>{state.request_cancel();finish_check(source,owner,scratch,verified,token)}
 };
 match finished{
  Err(failure)=>{let(error,returned)=failure;let returned_ref=&returned;let restored_words=returned_ref.as_slice();let restored=restored_words.as_ptr();let same=restored==original;drop(returned);
   if !same||error!=expected{return Err(Error::new(ErrorCode::InternalInvariantViolation));}Err(error)},
  Ok(returned)=>{drop(returned);Err(Error::new(ErrorCode::InternalInvariantViolation))}
 }
}

/// B/D/E沿真实fixture计划；worker完整返回后已无owner，统一seal并保留原错。
fn host(keys:&[u64],words:&[u64],state:&CancellationState,shortfall:u64)->Result<Outcome>{
 let constructed=U64KeySource::<K>::new(keys);let source=constructed?;let source_ref=&source;
 let created=ledger(source_ref,words,state,false,0,shortfall);let ledger=created?;let ledger_ref=&ledger;
 let result=worker(source_ref,words,ledger_ref,state);let before=ledger.snapshot();let sealed=ledger.seal();sealed?;
 let after=ledger.snapshot();let assembled=(result,before,after);Ok(assembled)
}

#[test]
fn joint_handoff_cancel_original_error_and_setup_budget_all_seal(){
 let keys=[11_u64,29,11];
 for mode in 0..3{let state=CancellationState::new();let mut words=[3_u64,11,29,11,1,0,3,1,2,2,0,4,0,0];if mode==1{words[2]=99;}
  let(result,before,after)=host(&keys,&words,&state,if mode==2{1}else{0}).unwrap();
  let expected=if mode==0{ErrorCode::Cancelled}else if mode==1{ErrorCode::CandidateRejected}else{ErrorCode::BudgetExceeded};
  assert_eq!(result,Err(Error::new(expected)));assert_eq!(before.used,before.exit);assert_eq!(before.pending,0);
  assert_eq!(after.used,after.exit);assert_eq!(after.pending,0);assert_eq!(after.state,LedgerState::Sealed);assert_eq!(after.high_water,before.high_water);
  assert_eq!(after.high_water,after.borrowed+after.exit+112+if mode==2{0}else{1});
  super::std::println!("07F joint mode={mode} E={} U={} P={} H={}",after.exit,after.used,after.pending,after.high_water);
 }
}
