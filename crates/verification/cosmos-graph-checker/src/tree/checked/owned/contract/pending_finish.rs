//! Pending单列额度、恢复同一Prepared及同上下文重试；成功后只快照包装。
use cosmos_foundation::{CancellationState,Error,ErrorCode,Result};
use cosmos_index::U64KeySource;
use cosmos_runtime::{ResourceLedger,LedgerSnapshot,LedgerState};
use super::{K,fixture::{ledger,load,marks}};
use super::super::check_owned_source_tree;
use super::super::super::OwnedSourceTreeResult;
pub(super) type Value=(OwnedSourceTreeResult<K>,bool,LedgerSnapshot);
pub(super) type Outcome=(Result<Value>,LedgerSnapshot);

/// 所有准备和Pending失败均结束完整owner。首finish错误核身份、责任和快照；
/// Pending.cancel后使用原返回P重试。任何成功finish之后仅聚合返回。
fn worker(source:&U64KeySource<'_,K>,words:&[u64],ledger:&ResourceLedger,state:&CancellationState,cancel_retry:bool)->Result<Value>{
 let token=state.token();let loaded=load(ledger,words);let owner=loaded?;let n=source.len();let allocated=marks(ledger,n);let scratch=allocated?;
 let checked=match check_owned_source_tree(source,owner,scratch,token){Ok(value)=>value,Err(failure)=>{let(error,returned)=failure;drop(returned);return Err(error)}};
 let prepared=match checked.try_prepare_for(source){Ok(value)=>value,Err(failure)=>{let(error,returned)=failure;drop(returned);return Err(error)}};
 let prepared_ref=&prepared.owner;let original_words=prepared_ref.as_slice();let original=original_words.as_ptr();let locked=ledger.lock(1);let pending=locked?;let before=ledger.snapshot();
 let first=prepared.finish_for_return(token);
 let returned=match first{
  Ok(value)=>{let assembled=(value,false,before);return Ok(assembled)},
  Err(failure)=>{let(error,returned)=failure;let returned_ref=&returned.owner;let restored_words=returned_ref.as_slice();let restored=restored_words.as_ptr();let after=ledger.snapshot();
   let expected_error=Error::new(ErrorCode::InternalInvariantViolation);let valid=error==expected_error&&restored==original&&after==before;
   if !valid{pending.cancel();drop(returned);return Err(Error::new(ErrorCode::InternalInvariantViolation));}returned}
 };
 pending.cancel();if cancel_retry{state.request_cancel();}
 let second=returned.finish_for_return(token);
 match second{Ok(value)=>{let assembled=(value,true,before);Ok(assembled)},Err(failure)=>{let(error,returned)=failure;drop(returned);Err(error)}}
}

/// allowance=1单列Pending；正常成功Closed后不seal，失败worker回收后才seal。
fn host(keys:&[u64],words:&[u64],state:&CancellationState,shortfall:u64,cancel_retry:bool)->Result<Outcome>{
 let constructed=U64KeySource::<K>::new(keys);let source=constructed?;let source_ref=&source;
 let created=ledger(source_ref,words,state,true,1,shortfall);let ledger=created?;let ledger_ref=&ledger;
 let result=worker(source_ref,words,ledger_ref,state,cancel_retry);let result_ref=&result;
 match result_ref{Err(_)=>{let sealed=ledger.seal();sealed?;},Ok(_)=>{}}
 let after=ledger.snapshot();let assembled=(result,after);Ok(assembled)
}

#[test]
fn pending_retry_complete_owner_success_and_failure_cleanup(){
 let keys=[29_u64];let words=[1_u64,29,0,0];
 let state=CancellationState::new();let(result,after)=host(&keys,&words,&state,0,false).unwrap();let(value,retried,before)=result.unwrap();
 assert!(retried);assert_eq!(before.pending,1);assert_eq!(after.pending,0);assert_eq!(after.state,LedgerState::ClosedWithResult);assert_eq!(after.used,before.used);assert_eq!(after.high_water,before.high_water);
 {let reader=value.reader().unwrap();assert_eq!(reader.read_source(reader.source_position(0).unwrap()).unwrap(),29);}
 drop(value);
 for cancel in [false,true]{let state=CancellationState::new();let(result,after)=host(&keys,&words,&state,if cancel{0}else{1},cancel).unwrap();
  assert_eq!(result.err(),Some(Error::new(if cancel{ErrorCode::Cancelled}else{ErrorCode::BudgetExceeded})));
  assert_eq!(after.used,after.exit);assert_eq!(after.pending,0);assert_eq!(after.state,LedgerState::Sealed);
  assert_eq!(after.high_water,after.borrowed+after.exit+32+40+if cancel{1}else{0});super::std::println!("07F pending cancel={cancel} E={} U={} P={} H={}",after.exit,after.used,after.pending,after.high_water);
 }
}
