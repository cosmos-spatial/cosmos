//! 真实clone与两个Reader同时生存的取消接缝；借用/clone结束后统一seal。
use cosmos_foundation::{CancellationState,Error,ErrorCode,Result};
use cosmos_runtime::{ResourceLedger,LedgerSnapshot,LedgerState};
use super::{OwnedSourceTreeResult as G,Plan,scan};
#[path="read_cancel_cost.rs"]mod cost;
pub(super) type Outcome=(Result<()>,LedgerSnapshot,LedgerSnapshot);

fn plan<K>(result:&G<K>,reference:&[u64],state:&CancellationState)->Result<Plan>{
 let error=Error::new(ErrorCode::RepresentationCapacityExceeded);let planned=super::read_plan(result,reference,state,0);let plans=planned?;let(b,e,r,l)=plans;
 let quoted=cost::quote::<K>();let control=quoted?;let mut checked=control.checked_sub(e);let mut numeric=checked.ok_or(error);let added=numeric?;
 checked=r.checked_add(added);numeric=checked.ok_or(error);let reserved=numeric?;checked=l.checked_add(added);numeric=checked.ok_or(error);let limit=numeric?;
 let assembled=(b,control,reserved,limit);Ok(assembled)
}
fn host<K>(result:&G<K>,reference:&[u64],state:&CancellationState)->Result<Outcome>{
 let planned=plan(result,reference,state);let plans=planned?;let(b,e,r,l)=plans;let created=ResourceLedger::new(b,e,r,l);let ledger=created?;let ledger_ref=&ledger;
 let read=worker(result,reference,state);let before=ledger.snapshot();let sealed=ledger_ref.seal();sealed?;let after=ledger.snapshot();let assembled=(read,before,after);Ok(assembled)
}
fn worker<K>(result:&G<K>,reference:&[u64],state:&CancellationState)->Result<()>{
 let cloned=result.try_clone();let shared=cloned?;let shared_ref=&shared;
 let read=with_readers(result,shared_ref,reference,state);drop(shared);read
}
/// 位置、NodeKind与各完整Result保留至第二步；同payload的另一Reader先核身份。
fn with_readers<K>(original:&G<K>,shared:&G<K>,reference:&[u64],state:&CancellationState)->Result<()>{
 let token=state.token();let first=original.reader();let first=first?;let second=shared.reader();let second=second?;let first_ref=&first;let second_ref=&second;
 let located=first_ref.node_position(0);let position=located?;let read=first_ref.read_node(position);let kind=read?;
 let identity=second_ref.read_node(position);match identity{Err(error) if error.code==ErrorCode::ContractMismatch=>{},_=>return Err(Error::new(ErrorCode::InternalInvariantViolation))}
 let located_source=first_ref.source_position(0);let source=located_source?;let source_identity=second_ref.read_source(source);
 match source_identity{Err(error) if error.code==ErrorCode::ContractMismatch=>{},_=>return Err(Error::new(ErrorCode::InternalInvariantViolation))}
 let mut cursor=0;let first_step=scan::source_step(first_ref,reference,&mut cursor,token);let complete=first_step?;let before=cursor;
 if complete||before!=256{return Err(Error::new(ErrorCode::InternalInvariantViolation));}
 state.request_cancel();let second_step=scan::source_step(first_ref,reference,&mut cursor,token);let after=cursor;
 let _retained=&kind;
 match second_step{Err(error) if error.code==ErrorCode::Cancelled&&before==after=>Err(error),_=>Err(Error::new(ErrorCode::InternalInvariantViolation))}
}
#[test]
fn clone_two_readers_cancel_and_error_end_borrows_seal_and_keep_original(){
 let keys:super::std::vec::Vec<u64>=(0..257).collect();let result=super::published_fixture(&keys);
 for bad in [false,true]{let mut reference=keys.clone();if bad{reference[0]=999;}let state=CancellationState::new();let(read,before,after)=host(&result,&reference,&state).unwrap();
  assert_eq!(read,Err(Error::new(if bad{ErrorCode::CandidateRejected}else{ErrorCode::Cancelled})));
  assert_eq!(before.used,before.exit);assert_eq!(after.used,after.exit);assert_eq!(after.pending,0);assert_eq!(after.state,LedgerState::Sealed);assert_eq!(after.high_water,before.high_water);assert_eq!(after.high_water,after.borrowed+after.exit);
  {let reader=result.reader().unwrap();assert_eq!(reader.read_source(reader.source_position(256).unwrap()).unwrap(),256);}
  super::std::println!("07F read_cancel bad={bad} B={} E={} U={} P={} H={}",after.borrowed,after.exit,after.used,after.pending,after.high_water);
 }
}
