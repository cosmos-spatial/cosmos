//! 计量宿主外的确定性私有接缝、位图及同状态取消驱动。
extern crate std;
use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode};
use cosmos_graph_schema::SourceTreeCandidateView;
use cosmos_index::U64KeySource;
use cosmos_memory::{BufferLayout, Building, Frozen};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger, resource_entry_control_cost};
use super::{finish_check,handoff_checked,verify_frozen};
use super::super::{marks::prepare_marks,scan::scan_step};
struct Kind;

// 驱动准备不作为完整宿主证据；E 使用真实 Checker 与账目入口保守和，
// 没有 E=0 或任意大额度。公开完整宿主另按其全部父帧核验。
fn ledger(borrowed:u64,words:usize,bytes:u64) -> ResourceLedger {
    let e=crate::source_tree_checker_control_cost::<Kind>().unwrap()+resource_entry_control_cost::<u64>().unwrap();
    let l=borrowed+e+8*words as u64+bytes;
    ResourceLedger::new(borrowed,e,l,l).unwrap()
}
fn frozen<'l>(ledger:&'l ResourceLedger,words:&[u64]) -> BudgetedBuffer<'l,u64,Frozen> {
    let mut owner=BudgetedBuffer::try_allocate(ledger,BufferLayout::for_capacity(words.len() as u64).unwrap()).unwrap();
    { let mut loan=owner.loan();for &word in words {loan.append(word).unwrap();} }
    owner.freeze(words.len()).ok().expect("完整初始化")
}
fn scratch(ledger:&ResourceLedger,bytes:u64) -> BudgetedBuffer<'_,u8,Building> {
    BudgetedBuffer::try_allocate(ledger,BufferLayout::for_capacity(bytes).unwrap()).unwrap()
}
fn comb(n:usize) -> std::vec::Vec<u64> {
    let count=2*n-1;let mut words=std::vec![0;2*count];
    for i in 0..n-1 { words[i]=(n-1+i) as u64; words[count+i]=if i==n-2 {(count-1) as u64}else{(i+1) as u64}; }
    for i in 0..n { words[n-1+i]=(n-1-i) as u64; }
    words
}

#[test]
fn same_state_step_256_cancel_preserves_cursor_and_marks_then_terminates() {
    let keys=[3;129];let words=comb(129);
    let source=U64KeySource::<Kind>::new(&keys).unwrap();
    let ledger=ledger(8*(keys.len()+words.len()) as u64,words.len(),49);
    let owner=frozen(&ledger,&words);let mut scratch=scratch(&ledger,49);
    let view=SourceTreeCandidateView::from_packed(&source,owner.as_slice(),CancellationToken::empty()).unwrap();
    let state=CancellationState::new();let mut next=0;
    {
        let mut ready=prepare_marks(&mut scratch,385,state.token()).ok().expect("真实完整reset");
        assert!(!scan_step(&view,129,257,256,&mut ready,&mut next,state.token()).unwrap());
        assert_eq!(next,256);
        let before:std::vec::Vec<_>=(0..385).map(|i|ready.test(i).unwrap()).collect();
        state.request_cancel();
        assert_eq!(scan_step(&view,129,257,256,&mut ready,&mut next,state.token()),Err(Error::new(ErrorCode::Cancelled)));
        assert_eq!(next,256);
        for i in 0..385 {assert_eq!(ready.test(i).unwrap(),before[i as usize]);}
    }
    drop(scratch);drop(owner);ledger.seal().unwrap();
}

#[test]
fn new_worker_after_non_cancel_failure_resets_all_marks_and_cursor() {
    let keys=[7;2];let bad=[1,0,0,2,0,0];let good=[1,0,1,2,0,0];
    let source=U64KeySource::<Kind>::new(&keys).unwrap();
    let ledger=ledger(8*(keys.len()+bad.len()+good.len()) as u64,6,1);
    let mut scratch=scratch(&ledger,1);
    let owner=frozen(&ledger,&bad);
    assert_eq!(verify_frozen(&source,&owner,&mut scratch,CancellationToken::empty()),Err(Error::new(ErrorCode::CandidateRejected)));
    assert_eq!(scratch.as_slice(),&[7]);drop(owner);
    let owner=frozen(&ledger,&good);
    assert_eq!(verify_frozen(&source,&owner,&mut scratch,CancellationToken::empty()),Ok(()));
    assert_eq!(scratch.as_slice(),&[15]);
    drop(scratch);drop(owner);ledger.seal().unwrap();
}

#[test]
fn real_success_drop_then_same_state_cancel_handoff_returns_same_frozen() {
    let keys=[6;2];let words=[1,0,1,2,0,0];
    let source=U64KeySource::<Kind>::new(&keys).unwrap();
    let ledger=ledger(64,6,1);let e=ledger.snapshot().exit;
    let owner=frozen(&ledger,&words);let ptr=owner.as_slice().as_ptr();let mut scratch=scratch(&ledger,1);
    let state=CancellationState::new();
    verify_frozen(&source,&owner,&mut scratch,state.token()).unwrap();
    assert_eq!(ledger.snapshot().used,e+49);
    drop(scratch);
    assert_eq!(ledger.snapshot().used,e+48);
    state.request_cancel();
    let (error,returned)=match handoff_checked(&source,owner,state.token()) {Err(pair)=>pair,Ok(_)=>panic!("最后取消不得签发")};
    assert_eq!(error,Error::new(ErrorCode::Cancelled));
    assert_eq!(returned.as_slice(),&words);assert_eq!(returned.as_slice().as_ptr(),ptr);assert_eq!(returned.capacity(),6);
    assert_eq!(ledger.snapshot().used,e+48);assert_eq!(ledger.snapshot().high_water,64+e+49);
    drop(returned);ledger.seal().unwrap();assert_eq!(ledger.snapshot().used,e);
}

#[test]
fn real_rejection_then_same_state_cancel_finish_keeps_error_and_drops_scratch() {
    let keys=[6;2];let words=[1,0,0,2,0,0];
    let source=U64KeySource::<Kind>::new(&keys).unwrap();
    let ledger=ledger(64,6,1);let e=ledger.snapshot().exit;
    let owner=frozen(&ledger,&words);let ptr=owner.as_slice().as_ptr();let mut scratch=scratch(&ledger,1);
    let state=CancellationState::new();
    let verified=verify_frozen(&source,&owner,&mut scratch,state.token());
    assert_eq!(verified,Err(Error::new(ErrorCode::CandidateRejected)));
    state.request_cancel();
    let (error,returned)=match finish_check(&source,owner,scratch,verified,state.token()) {Err(pair)=>pair,Ok(_)=>panic!("真实错误不得签发")};
    assert_eq!(error,Error::new(ErrorCode::CandidateRejected));
    assert_eq!(returned.as_slice(),&words);assert_eq!(returned.as_slice().as_ptr(),ptr);assert_eq!(returned.capacity(),6);
    assert_eq!(ledger.snapshot().used,e+48);assert_eq!(ledger.snapshot().high_water,64+e+49);
    drop(returned);ledger.seal().unwrap();assert_eq!(ledger.snapshot().used,e);
}

#[test]
fn prepare_capacity_and_cancelled_reset_end_returned_borrows() {
    let ledger=ledger(0,0,1);let e=ledger.snapshot().exit;
    let mut empty=scratch(&ledger,0);
    let error=match prepare_marks(&mut empty,4,CancellationToken::empty()) {Err(error)=>error,Ok(_)=>panic!("零容量须拒绝")};
    assert_eq!(error,Error::new(ErrorCode::RepresentationCapacityExceeded));
    assert_eq!(empty.len(),0);drop(empty);
    let mut scratch=scratch(&ledger,1);
    {let mut loan=scratch.loan();loan.append(0xa5).unwrap();}
    let state=CancellationState::new();state.request_cancel();
    let error=match prepare_marks(&mut scratch,4,state.token()) {Err(error)=>error,Ok(_)=>panic!("reset须观察取消")};
    assert_eq!(error,Error::new(ErrorCode::Cancelled));
    assert_eq!(scratch.as_slice(),&[0xa5]);assert_eq!(scratch.capacity(),1);
    drop(scratch);ledger.seal().unwrap();assert_eq!(ledger.snapshot().used,e);
    assert_eq!(super::super::arithmetic::add64(u64::MAX,1),Err(Error::new(ErrorCode::RepresentationCapacityExceeded)));
}
