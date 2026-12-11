//! 共享私有step的确定性取消；驱动断言、oracle与Vec不属于受控生产宿主。

extern crate std;

use std::{println, vec};
use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode};
use cosmos_graph_schema::{SourceTreeCandidateView, SourceTreeLayout};
use cosmos_index::U64KeySource;
use cosmos_memory::{Building, OwnedBuffer};
use cosmos_runtime::{BudgetedBuffer, LedgerState, ResourceLedger, resource_entry_control_cost, two_buffer_control_cost};
use crate::{build_source_tree, source_tree_producer_control_cost};
use super::{emit_step::emit_step, word::word_at};

#[path = "../../tests/tree_support/cost.rs"]
mod host_cost;
#[path = "../../tests/tree_support/oracle.rs"]
mod oracle;

struct Kind;

fn control() -> u64 {
    host_cost::outer::<Kind>().unwrap()+[
        two_buffer_control_cost::<u64>().unwrap(),resource_entry_control_cost::<u64>().unwrap(),
        source_tree_producer_control_cost::<Kind>().unwrap(),host_cost::primitive::<Kind>().unwrap(),
        host_cost::query::<Kind>().unwrap(),
    ].into_iter().max().unwrap()
}

#[test]
fn real_owner_step_256_cancel_same_state_then_new_complete_build_restarts() {
    let keys = vec![7_u64;129];
    let source = U64KeySource::<Kind>::new(&keys).unwrap();
    let layout = SourceTreeLayout::new(source.len()).unwrap();
    let borrowed = u64::try_from(keys.len()*8).unwrap();
    let exit = control();
    let payload = layout.allocation_layout().allocation_bytes();
    let limit = borrowed+exit+payload;
    let ledger = ResourceLedger::new(borrowed,exit,limit,limit).unwrap();
    {
        let mut owner = BudgetedBuffer::try_allocate(&ledger,layout.allocation_layout()).unwrap();
        let mut loan = owner.loan();
        // 与build相同的实际布局/足够容量/空前缀建立私有step前件。
        loan.truncate(0).unwrap();
        let state = CancellationState::new();
        assert_eq!(emit_step(layout.node_count(),layout.element_count(),&mut loan,state.token()),Ok(false));
        assert_eq!(loan.len(),256);
        assert_eq!(loan.read(0),Ok(1));
        assert_eq!(loan.read(127),Ok(255));
        assert_eq!(loan.read(128),Ok(0));
        assert_eq!(loan.read(255),Ok(127));
        let before = loan.as_slice().to_vec();
        state.request_cancel();
        assert_eq!(emit_step(layout.node_count(),layout.element_count(),&mut loan,state.token()),
            Err(Error::new(ErrorCode::Cancelled)));
        assert_eq!(loan.len(),256);
        assert_eq!(loan.as_slice(),before);
        assert_eq!(SourceTreeCandidateView::from_packed(&source,loan.as_slice(),CancellationToken::empty()).err(),
            Some(Error::new(ErrorCode::CandidateRejected)));
        // 旧调用已结束；新完整入口自己truncate0，不换token继续旧step。
        assert_eq!(build_source_tree(&source,&mut loan,CancellationToken::empty()),Ok(()));
        assert_eq!(loan.len(),514);
        oracle::verify_heap_packed(&keys,loan.as_slice());
        assert_eq!(ledger.snapshot().used,exit+payload);
    }
    ledger.seal().unwrap();
    let snapshot = ledger.snapshot();
    assert_eq!(snapshot.state,LedgerState::Sealed);
    assert_eq!(snapshot.used,exit);
    assert_eq!(snapshot.pending,0);
    assert_eq!(snapshot.borrowed,borrowed);
    assert_eq!(snapshot.high_water,limit);
    assert_eq!(snapshot.reserved,limit);
    assert_eq!(snapshot.limit,limit);
    println!("07B同状态step256→取消保持256字，decoder拒绝；旧调用终止，新完整build重建514字，真实owner回收后封账={snapshot:?}");
}

#[test]
fn actual_layout_word_boundaries_and_empty_step_cancel_observation() {
    let keys = [1_u64,1];
    let source = U64KeySource::<Kind>::new(&keys).unwrap();
    let layout = SourceTreeLayout::new(source.len()).unwrap();
    assert_eq!(word_at(layout.node_count(),layout.element_count()),Err(Error::new(ErrorCode::InternalInvariantViolation)));
    assert_eq!(word_at(layout.node_count(),usize::MAX),Err(Error::new(ErrorCode::InternalInvariantViolation)));
    let empty = U64KeySource::<Kind>::new(&[]).unwrap();
    let layout = SourceTreeLayout::new(empty.len()).unwrap();
    assert_eq!(word_at(layout.node_count(),0),Err(Error::new(ErrorCode::InternalInvariantViolation)));
    assert_eq!(word_at(layout.node_count(),usize::MAX),Err(Error::new(ErrorCode::InternalInvariantViolation)));
    let mut owner = OwnedBuffer::<u64,Building>::try_allocate(layout.allocation_layout()).unwrap();
    let mut loan = owner.loan();
    let state = CancellationState::new();
    // 先验证未取消空步完成，再单独验证同状态取消；取消后不再续跑step。
    assert_eq!(emit_step(layout.node_count(),layout.element_count(),&mut loan,state.token()),Ok(true));
    state.request_cancel();
    assert_eq!(emit_step(layout.node_count(),layout.element_count(),&mut loan,state.token()),Err(Error::new(ErrorCode::Cancelled)));
    assert_eq!(loan.len(),0);
}
