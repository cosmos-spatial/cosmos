use cosmos_foundation::{CancellationState,Error,ErrorCode,Result};
use cosmos_graph_schema::OwnedSourceTreeCandidateView;
use cosmos_index::U64KeySource;
use cosmos_memory::Frozen;
use cosmos_runtime::{BudgetedBuffer,LedgerSnapshot,ResourceLedger};
use super::{std,K,fixture::{ledger,load,marks},super::super::key_step::compare_key_step};
type Counts=(usize,usize);
type Outcome=(Result<Counts>,LedgerSnapshot,LedgerSnapshot);

/// 同一最终View比较一步后请求取消；返回成功计数表示取消/游标保持均已核实。
fn compare_work(source:&U64KeySource<'_,K>,owner:&BudgetedBuffer<'_,u64,Frozen>,state:&CancellationState)->Result<Counts>{
 let token=state.token();let decoded=OwnedSourceTreeCandidateView::from_packed(source,owner.as_slice(),token);let view=decoded?;
 let mut next=0;let first=compare_key_step(source,&view,257,&mut next,token);let complete=first?;
 let before=next;if complete||before!=256{return Err(Error::new(ErrorCode::InternalInvariantViolation));}
 state.request_cancel();let second=compare_key_step(source,&view,257,&mut next,token);
 match second{Err(error) if error.code==ErrorCode::Cancelled=>{},_=>return Err(Error::new(ErrorCode::InternalInvariantViolation))}
 let after=next;if before!=after{return Err(Error::new(ErrorCode::InternalInvariantViolation));}let counts=(before,after);Ok(counts)
}
/// B含完整keys、手工块、State及保守Source控制；final+marks按实际布局预留。
/// 所有View/Loan结束后真实释放两个owner并seal；不把本阶段冒称生产全入口。
fn key_compare_cancel_host(keys:&[u64],words:&[u64],state:&CancellationState,shortfall:u64,cancel_before:bool)->Result<Outcome>{
 let constructed=U64KeySource::<K>::new(keys);let source=constructed?;
 let source_ref=&source;let created=ledger(source_ref,words,state,false,0,shortfall);let ledger=created?;let ledger_ref=&ledger;
 if cancel_before{state.request_cancel();}let result=key_worker(source_ref,words,ledger_ref,state);let before=ledger.snapshot();
 let sealed=ledger.seal();sealed?;let after=ledger.snapshot();let assembled=(result,before,after);Ok(assembled)
}
/// load、marks和比较的所有早退均先结束owner，再把完整Result交回宿主seal。
fn key_worker(source:&U64KeySource<'_,K>,words:&[u64],ledger:&ResourceLedger,state:&CancellationState)->Result<Counts>{
 let loaded=load(ledger,words);let owner=loaded?;let n=source.len();let allocated=marks(ledger,n);let scratch=allocated?;
 let result=compare_work(source,&owner,state);drop(scratch);drop(owner);result
}
pub(super) fn comb_words(keys:&[u64])->std::vec::Vec<u64>{
 let n=keys.len();if n==0{return std::vec![0];}let nodes=2*n-1;let mut words=std::vec![n as u64];words.extend_from_slice(keys);let tree_start=words.len();words.resize(tree_start+2*nodes,0);
 for i in 0..n-1{words[tree_start+i]=(n-1+i)as u64;words[tree_start+nodes+i]=if i==n-2{(nodes-1)as u64}else{(i+1)as u64};}
 for i in 0..n{words[tree_start+n-1+i]=(n-1-i)as u64;}words
}
#[test]
fn real_257_key_step_cancel_keeps_cursor_and_final_owners_clean(){
 let keys:std::vec::Vec<u64>=(0..257).map(|i|i%13).collect();let words=comb_words(&keys);let state=CancellationState::new();
 let(result,before,after)=key_compare_cancel_host(&keys,&words,&state,0,false).unwrap();assert_eq!(result,Ok((256,256)));
 assert_eq!(before.pending,0);assert_eq!(before.used,before.exit);assert_eq!(after.used,after.exit);assert_eq!(after.pending,0);assert_eq!(after.state,cosmos_runtime::LedgerState::Sealed);assert_eq!(after.high_water,before.high_water);
 std::println!("07F key_cancel B={} E={} peak_dynamic={} H={}",before.borrowed,before.exit,before.high_water-before.borrowed-before.exit,before.high_water);
}
#[test]
fn key_setup_budget_and_cancel_cleanup_seal_and_keep_history(){
 let keys:std::vec::Vec<u64>=(0..257).collect();let words=comb_words(&keys);
 for cancel in [false,true]{let state=CancellationState::new();let(result,before,after)=key_compare_cancel_host(&keys,&words,&state,if cancel{0}else{1},cancel).unwrap();
  assert_eq!(result,Err(Error::new(if cancel{ErrorCode::Cancelled}else{ErrorCode::BudgetExceeded})));
  assert_eq!(after.used,after.exit);assert_eq!(after.pending,0);assert_eq!(after.state,cosmos_runtime::LedgerState::Sealed);assert_eq!(after.high_water,before.high_water);
  let dm=super::fixture::marks_layout(257).unwrap().allocation_bytes();assert_eq!(after.high_water,after.borrowed+after.exit+words.len()as u64*8+if cancel{dm}else{0});
 }
}
#[test]
fn last_key_after_256_boundary_is_compared_and_rejected(){
 let keys:std::vec::Vec<u64>=(0..257).collect();let mut words=comb_words(&keys);words[257]=999;
 let source=U64KeySource::<K>::new(&keys).unwrap();let state=CancellationState::new();let ledger=ledger(&source,&words,&state,false,0,0).unwrap();let e=ledger.snapshot().exit;
 let owner=load(&ledger,&words).unwrap();let pointer=owner.as_slice().as_ptr();let scratch=marks(&ledger,source.len()).unwrap();
 let(error,returned)=match crate::check_owned_source_tree(&source,owner,scratch,state.token()){Err(value)=>value,Ok(_)=>panic!("最后一键错误必须拒绝")};
 assert_eq!(error,Error::new(ErrorCode::CandidateRejected));assert_eq!(returned.as_slice().as_ptr(),pointer);assert_eq!(ledger.snapshot().used,e+words.len() as u64*8);drop(returned);ledger.seal().unwrap();assert_eq!(ledger.snapshot().used,e);
}
