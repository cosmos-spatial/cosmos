//! 有限联合Checker、恢复及同状态取消驱动；所有fixture作用于最终完整块。
extern crate std;
mod fixture;
mod stage;
mod cost;
mod joint_handoff;
mod pending_finish;
mod handoff_cost;
use cosmos_foundation::{CancellationState,Error,ErrorCode};
use cosmos_index::U64KeySource;
use super::check_owned_source_tree;
use fixture::{load,marks,ledger,check_same};
struct K;

#[test]
fn same_final_bad_key_and_tree_rejected_same_owner_scratch_reclaimed(){
 let keys=[11_u64,29,11];let source=U64KeySource::<K>::new(&keys).unwrap();let state=CancellationState::new();
 let good=[3_u64,11,29,11,1,0,3,1,2,2,0,4,0,0];let mut bad_key=good;bad_key[2]=99;let mut bad_tree=good;bad_tree[8]=1;
 for words in [&bad_key[..],&bad_tree[..]]{
  let ledger=ledger(&source,words,&state,false,0,0).unwrap();let e=ledger.snapshot().exit;
  let owner=load(&ledger,words).unwrap();let original=owner.as_slice().as_ptr();let scratch=marks(&ledger,source.len()).unwrap();
  let checked=check_owned_source_tree(&source,owner,scratch,state.token());
  let(error,returned)=match checked{Err(value)=>value,Ok(_)=>panic!("坏最终块不能签发")};
  assert_eq!(error,Error::new(ErrorCode::CandidateRejected));assert_eq!(returned.as_slice().as_ptr(),original);check_same(returned.as_slice(),words).unwrap();
  assert_eq!(ledger.snapshot().used,e+112);assert_eq!(ledger.snapshot().pending,0);drop(returned);ledger.seal().unwrap();assert_eq!(ledger.snapshot().used,e);
 }
}

#[test]
fn independent_handmade_tree_accepts_and_prepare_checks_real_source_even_empty(){
 for keys in [std::vec![],std::vec![11_u64,29,11]]{
  let words=if keys.is_empty(){std::vec![0]}else{std::vec![3,11,29,11,1,0,3,1,2,2,0,4,0,0]};
  let source=U64KeySource::<K>::new(&keys).unwrap();let foreign=U64KeySource::<K>::new(&keys).unwrap();let state=CancellationState::new();
  let ledger=ledger(&source,&words,&state,true,0,0).unwrap();let e=ledger.snapshot().exit;
  let owner=load(&ledger,&words).unwrap();let original=owner.as_slice().as_ptr();let scratch=marks(&ledger,source.len()).unwrap();
  let checked=match check_owned_source_tree(&source,owner,scratch,state.token()){Ok(value)=>value,Err(_)=>panic!("独立合法树应通过")};
  let before=ledger.snapshot();let(error,returned)=match checked.try_prepare_for(&foreign){Err(value)=>value,Ok(_)=>panic!("异源不得准备")};
  assert_eq!(error,Error::new(ErrorCode::ContractMismatch));assert_eq!(returned.source as *const _,&source as *const _);assert_eq!(returned.candidate.as_slice().as_ptr(),original);assert_eq!(ledger.snapshot(),before);
  drop(returned);ledger.seal().unwrap();assert_eq!(ledger.snapshot().used,e);
 }
}

#[test]
fn prepare_control_budget_failure_restores_same_source_frozen_and_charge(){
 let keys=[11_u64,29,11];let words=[3_u64,11,29,11,1,0,3,1,2,2,0,4,0,0];let source=U64KeySource::<K>::new(&keys).unwrap();let state=CancellationState::new();
 let ledger=ledger(&source,&words,&state,false,0,0).unwrap();let e=ledger.snapshot().exit;
 let owner=load(&ledger,&words).unwrap();let original=owner.as_slice().as_ptr();let scratch=marks(&ledger,source.len()).unwrap();
 let checked=match check_owned_source_tree(&source,owner,scratch,state.token()){Ok(value)=>value,Err(_)=>panic!("完整手工候选应通过")};let before=ledger.snapshot();
 let(error,returned)=match checked.try_prepare_for(&source){Err(value)=>value,Ok(_)=>panic!("控制额度不足应失败")};
 assert_eq!(error,Error::new(ErrorCode::BudgetExceeded));assert_eq!(returned.source as *const _,&source as *const _);assert_eq!(returned.candidate.as_slice().as_ptr(),original);check_same(returned.candidate.as_slice(),&words).unwrap();assert_eq!(ledger.snapshot(),before);
 drop(returned);ledger.seal().unwrap();assert_eq!(ledger.snapshot().used,e);
}
