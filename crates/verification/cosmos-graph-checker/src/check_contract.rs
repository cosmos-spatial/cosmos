//! 私有步骤及最后 handoff 的确定性检查；测试驱动不计入受控宿主。

use cosmos_foundation::{CancellationState, Error, ErrorCode};
use cosmos_memory::{BufferLayout, Frozen};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger, LedgerState};
use super::{CancellationToken, DirectedGraphSource, TopologyCsrCandidateView, verify_frozen, handoff_checked, check_directed_topology_csr};
use crate::{rows::rows_step, offsets::offsets_step};

fn frozen<'l>(ledger: &'l ResourceLedger, words: &[u64]) -> BudgetedBuffer<'l,u64,Frozen> {
    let mut owner = BudgetedBuffer::try_allocate(ledger,BufferLayout::for_capacity(words.len() as u64).unwrap()).unwrap();
    {
        let mut loan = owner.loan();
        for &word in words { loan.append(word).unwrap(); }
    }
    owner.freeze(words.len()).ok().expect("完整初始化可以冻结")
}

#[test]
fn real_step_boundary_keeps_previous_and_cancel_does_not_advance() {
    let sources = [0u64;256];
    let targets = [0u64;256];
    let mut words = [0u64;772];
    words[0]=1; words[1]=256; words[515]=256;
    for index in 0..255 { words[516+index]=index as u64; }
    words[771]=254;
    let source = DirectedGraphSource::new(1,&sources,&targets,CancellationToken::empty()).unwrap();
    let other = DirectedGraphSource::new(1,&sources,&targets,CancellationToken::empty()).unwrap();
    let view = TopologyCsrCandidateView::from_packed(&source,&words,CancellationToken::empty()).unwrap();
    let (mut row,mut slot,mut end,mut previous,mut have)=(0,0,0,0,false);
    let state = CancellationState::new();
    assert!(!rows_step(&source,&view,1,256,&mut row,&mut slot,&mut end,&mut previous,&mut have,state.token()).unwrap());
    assert_eq!((row,slot,end,previous,have),(1,255,256,254,true));
    state.request_cancel();
    assert_eq!(rows_step(&source,&view,1,256,&mut row,&mut slot,&mut end,&mut previous,&mut have,state.token()),Err(Error::new(ErrorCode::Cancelled)));
    assert_eq!((row,slot,end,previous,have),(1,255,256,254,true));
    assert_eq!(rows_step(&other,&view,1,256,&mut row,&mut slot,&mut end,&mut previous,&mut have,CancellationToken::empty()),Err(Error::new(ErrorCode::ContractMismatch)));
    assert_eq!(rows_step(&source,&view,1,256,&mut row,&mut slot,&mut end,&mut previous,&mut have,CancellationToken::empty()),Err(Error::new(ErrorCode::CandidateRejected)));
    assert_eq!((row,slot,end,previous,have),(1,255,256,254,true));
}

#[test]
fn empty_rows_consume_events_and_offsets_cancel_preserves_boundary() {
    let source = DirectedGraphSource::new(300,&[],&[],CancellationToken::empty()).unwrap();
    let mut words = [0u64;303]; words[0]=300;
    let view = TopologyCsrCandidateView::from_packed(&source,&words,CancellationToken::empty()).unwrap();
    let (mut row,mut slot,mut end,mut previous,mut have)=(0,0,0,0,false);
    assert!(!rows_step(&source,&view,300,0,&mut row,&mut slot,&mut end,&mut previous,&mut have,CancellationToken::empty()).unwrap());
    assert_eq!((row,slot,end,have),(256,0,0,false),"不能因slot==m提前完成未入的空行");
    assert!(rows_step(&source,&view,300,0,&mut row,&mut slot,&mut end,&mut previous,&mut have,CancellationToken::empty()).unwrap());
    assert_eq!(row,300);
    let (mut next,mut prior)=(0,0);
    let state = CancellationState::new();
    assert!(!offsets_step(&view,300,0,&mut next,&mut prior,state.token()).unwrap());
    assert_eq!((next,prior),(256,0));
    state.request_cancel();
    assert_eq!(offsets_step(&view,300,0,&mut next,&mut prior,state.token()),Err(Error::new(ErrorCode::Cancelled)));
    assert_eq!((next,prior),(256,0));
}

#[test]
fn entry_and_last_handoff_cancel_return_same_frozen_then_release_and_seal() {
    let inputs=[0,0];
    let source=DirectedGraphSource::new(1,&inputs,&inputs,CancellationToken::empty()).unwrap();
    let words=[1,2,0,0,0,0,0,2,0,1];
    let e=crate::directed_topology_checker_control_cost().unwrap();
    let ledger=ResourceLedger::new(0,e,e+4096,e+4096).unwrap();
    let owner=frozen(&ledger,&words);
    let address=owner.as_slice().as_ptr();
    let before=ledger.snapshot();
    let cancelled=CancellationState::new(); cancelled.request_cancel();
    let (error,returned)=match check_directed_topology_csr(&source,owner,cancelled.token()) {
        Err(failure)=>failure, Ok(_)=>panic!("入口取消不得成功"),
    };
    assert_eq!(error,Error::new(ErrorCode::Cancelled));
    assert_eq!(returned.as_slice(),&words); assert_eq!(returned.as_slice().as_ptr(),address);
    assert_eq!(ledger.snapshot(),before);
    verify_frozen(&source,&returned,CancellationToken::empty()).unwrap();
    let final_state=CancellationState::new(); final_state.request_cancel();
    let (error,returned)=match handoff_checked(&source,returned,final_state.token()) {
        Err(failure)=>failure, Ok(_)=>panic!("最后交接取消不得签发"),
    };
    assert_eq!(error,Error::new(ErrorCode::Cancelled));
    assert_eq!(returned.as_slice(),&words); assert_eq!(returned.as_slice().as_ptr(),address);
    assert_eq!(ledger.snapshot(),before);
    drop(returned); ledger.seal().unwrap();
    let snapshot=ledger.snapshot();
    assert_eq!(snapshot.state,LedgerState::Sealed); assert_eq!(snapshot.pending,0);
    assert_eq!(snapshot.used,e); assert_eq!(snapshot.high_water,before.high_water);
}

#[test]
fn rejected_frozen_is_unchanged_and_same_value_sources_require_new_full_check() {
    let inputs=[0,0];
    let source=DirectedGraphSource::new(1,&inputs,&inputs,CancellationToken::empty()).unwrap();
    let other=DirectedGraphSource::new(1,&inputs,&inputs,CancellationToken::empty()).unwrap();
    let bad=[1,2,0,0,0,0,0,2,0,0];
    let good=[1,2,0,0,0,0,0,2,0,1];
    let e=crate::directed_topology_checker_control_cost().unwrap();
    let ledger=ResourceLedger::new(0,e,e+4096,e+4096).unwrap();
    let owner=frozen(&ledger,&bad);
    let address=owner.as_slice().as_ptr();
    let (error,returned)=match check_directed_topology_csr(&source,owner,CancellationToken::empty()) {
        Err(failure)=>failure, Ok(_)=>panic!("同行重复必须拒绝"),
    };
    assert_eq!(error,Error::new(ErrorCode::CandidateRejected),"同行重复候选必须拒绝");
    assert_eq!(returned.as_slice(),&bad); assert_eq!(returned.as_slice().as_ptr(),address);
    drop(returned);
    let owner=frozen(&ledger,&good);
    let address=owner.as_slice().as_ptr();
    let checked=check_directed_topology_csr(&source,owner,CancellationToken::empty()).ok().expect("合法候选");
    assert_eq!(checked.packed_for(&other).unwrap_err(),Error::new(ErrorCode::ContractMismatch));
    assert_eq!(checked.packed_for(&source).unwrap(),&good);
    assert_eq!(checked.packed_for(&source).unwrap().as_ptr(),address);
    drop(checked);
    let owner=frozen(&ledger,&good);
    let checked=check_directed_topology_csr(&other,owner,CancellationToken::empty()).ok().expect("同值新Source完整重检可合法");
    assert_eq!(checked.packed_for(&other).unwrap(),&good);
    assert_eq!(checked.packed_for(&source).unwrap_err(),Error::new(ErrorCode::ContractMismatch));
    drop(checked); ledger.seal().unwrap();
    assert_eq!(ledger.snapshot().used,e);
}
