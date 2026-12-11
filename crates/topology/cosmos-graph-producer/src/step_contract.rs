//! 确定性驱动共享生产 step；测试断言/打印及夹具分配不属于生产宿主报价。
//! 每个取得后取消案例使用真实 BudgetedBuffer/Loan/ledger，未完成块不 freeze。

extern crate std;

use std::vec;
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result};
use cosmos_graph_schema::{DirectedGraphSource as Source,DirectedTopologyCsrLayout as Layout};
use cosmos_memory::LoanBuffer;
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,LedgerState,two_buffer_control_cost,resource_entry_control_cost};
use crate::{copy_count::copy_count_step,prefix::{prefix_step,prefix_loop},reverse::{reverse_scatter_step,reverse_scatter_loop},restore::{restore_step,restore_loop}};

#[path = "../tests/support/cost.rs"]
mod host_cost;

fn control() -> u64 {
    host_cost::HOST_PARENT.unwrap()+[
        two_buffer_control_cost::<u64>().unwrap(),resource_entry_control_cost::<u64>().unwrap(),
        crate::directed_topology_producer_control_cost().unwrap(),host_cost::HOST_K.unwrap(),host_cost::HOST_Q.unwrap(),
    ].into_iter().max().unwrap()
}

/// 测试驱动的真实取得/释放外壳；使用已单独核验的完整生产宿主 E。
fn with_owner(n: u64,m: u64,borrowed: u64,exercise: impl FnOnce(&mut LoanBuffer<'_,u64>)->Result<()>) -> Result<()> {
    let layout=Layout::new(n,m).unwrap();
    let payload=layout.allocation_layout().allocation_bytes();
    let exit=control(); let limit=borrowed+exit+payload;
    let ledger=ResourceLedger::new(borrowed,exit,limit,limit).unwrap();
    let business;
    {
        let mut owner=BudgetedBuffer::try_allocate(&ledger,layout.allocation_layout()).unwrap();
        let mut loan=owner.loan();
        loan.fill_to(layout.element_count(),0,CancellationToken::empty()).unwrap();
        business=exercise(&mut loan);
        assert_eq!(ledger.snapshot().used,exit+payload);
        // 取消候选只释放，不把 len 完整或某阶段 complete 当成整个图成功。
    }
    ledger.seal().unwrap();
    let snapshot=ledger.snapshot();
    assert_eq!(snapshot.state,LedgerState::Sealed); assert_eq!(snapshot.pending,0);
    assert_eq!(snapshot.used,exit); assert_eq!(snapshot.borrowed,borrowed);
    assert_eq!(snapshot.reserved,limit); assert_eq!(snapshot.limit,limit); assert_eq!(snapshot.high_water,limit);
    business
}

#[test]
fn copy_count_real_owner_256_257_preserves_exact_prefix_on_cancel() {
    for count in [256_usize,257] {
        let sources=vec![0;count]; let targets=vec![0;count];
        let source=Source::new(1,&sources,&targets,CancellationToken::empty()).unwrap();
        let result=with_owner(1,count as u64,(count*16) as u64,|loan| {
            let (_,s,t,o,_)=Layout::new(1,count as u64).unwrap().split_initialized_mut(loan.as_mut_slice()).unwrap();
            s.fill(88); t.fill(99);
            let mut cursor=0; let state=CancellationState::new();
            assert_eq!(copy_count_step(&source,s,t,o,&mut cursor,state.token()),Ok(count==256));
            assert_eq!(cursor,256); assert_eq!(o,&[0,256]);
            assert_eq!(&s[..256],&[0;256]); assert_eq!(&t[..256],&[0;256]);
            if count==257 { assert_eq!(s[256],88); assert_eq!(t[256],99); }
            let before=(s.to_vec(),t.to_vec(),o.to_vec()); state.request_cancel();
            let cancelled=copy_count_step(&source,s,t,o,&mut cursor,state.token());
            assert_eq!(cursor,256); assert_eq!(s,before.0); assert_eq!(t,before.1); assert_eq!(o,before.2);
            cancelled.map(|_|())
        });
        assert_eq!(result,Err(Error::new(ErrorCode::Cancelled)));
    }
}

#[test]
fn prefix_real_owner_256_257_preserves_cursor_sum_and_unprocessed_degree() {
    for count in [256_usize,257] {
        let result=with_owner(count as u64,count as u64,0,|loan| {
            let (_,_,_,o,_)=Layout::new(count as u64,count as u64).unwrap().split_initialized_mut(loan.as_mut_slice()).unwrap();
            o[1..].fill(1);
            let mut cursor=0; let mut sum=0; let state=CancellationState::new();
            assert_eq!(prefix_step(o,count as u64,&mut cursor,&mut sum,state.token()),Ok(count==256));
            assert_eq!(cursor,256); assert_eq!(sum,256);
            for (index,value) in o[..257].iter().enumerate() { assert_eq!(*value,index as u64); }
            if count==257 { assert_eq!(o[257],1); }
            let before=o.to_vec(); state.request_cancel();
            let cancelled=prefix_step(o,count as u64,&mut cursor,&mut sum,state.token());
            assert_eq!(cursor,256); assert_eq!(sum,256); assert_eq!(o,before);
            cancelled.map(|_|())
        });
        assert_eq!(result,Err(Error::new(ErrorCode::Cancelled)));
    }
}

#[test]
fn reverse_real_owner_256_257_preserves_stable_written_suffix_and_row_end() {
    for count in [256_usize,257] {
        let result=with_owner(1,count as u64,0,|loan| {
            let (_,s,_,o,out)=Layout::new(1,count as u64).unwrap().split_initialized_mut(loan.as_mut_slice()).unwrap();
            o[1]=count as u64; out.fill(u64::MAX);
            let mut cursor=count; let state=CancellationState::new();
            assert_eq!(reverse_scatter_step(s,o,out,&mut cursor,state.token()),Ok(count==256));
            assert_eq!(cursor,count-256); assert_eq!(o,&[0,(count-256) as u64]);
            for (index,value) in out.iter().enumerate().skip(count-256) { assert_eq!(*value,index as u64); }
            if count==257 { assert_eq!(out[0],u64::MAX); }
            let before=(o.to_vec(),out.to_vec()); state.request_cancel();
            let cancelled=reverse_scatter_step(s,o,out,&mut cursor,state.token());
            assert_eq!(cursor,count-256); assert_eq!(o,before.0); assert_eq!(out,before.1);
            cancelled.map(|_|())
        });
        assert_eq!(result,Err(Error::new(ErrorCode::Cancelled)));
    }
}

#[test]
fn restore_real_owner_256_257_counts_final_boundary_and_keeps_incomplete_state() {
    for count in [256_usize,257] {
        let n=(count-1) as u64;
        let result=with_owner(n,n,0,|loan| {
            let (_,_,_,o,_)=Layout::new(n,n).unwrap().split_initialized_mut(loan.as_mut_slice()).unwrap();
            for (index,value) in o.iter_mut().enumerate().skip(1) { *value=(index-1) as u64; }
            let mut cursor=0; let state=CancellationState::new();
            assert_eq!(restore_step(o,n,&mut cursor,state.token()),Ok(count==256));
            assert_eq!(cursor,256);
            for (index,value) in o[..256].iter().enumerate() { assert_eq!(*value,index as u64); }
            if count==257 { assert_eq!(o[256],255); assert_ne!(o[256],n); }
            let before=o.to_vec(); state.request_cancel();
            let cancelled=restore_step(o,n,&mut cursor,state.token());
            assert_eq!(cursor,256); assert_eq!(o,before);
            cancelled.map(|_|())
        });
        assert_eq!(result,Err(Error::new(ErrorCode::Cancelled)));
    }
}

#[test]
fn hand_listed_intermediate_offsets_are_restored_without_overwriting_unread_entries() {
    let result=with_owner(6,6,0,|loan| {
        let (_,s,_,o,out)=Layout::new(6,6).unwrap().split_initialized_mut(loan.as_mut_slice()).unwrap();
        s.copy_from_slice(&[2,0,2,2,0,3]); o.copy_from_slice(&[0,2,0,3,1,0,0]);
        prefix_loop(o,6,CancellationToken::empty()).unwrap();
        assert_eq!(o,&[0,2,2,5,6,6,6]);
        reverse_scatter_loop(s,o,out,CancellationToken::empty()).unwrap();
        assert_eq!(o,&[0,0,2,2,5,6,6]); assert_eq!(out,&[1,4,0,2,3,5]);
        restore_loop(o,6,CancellationToken::empty()).unwrap();
        assert_eq!(o,&[0,2,2,5,6,6,6]);
        Ok(())
    });
    assert_eq!(result,Ok(()));
}

#[test]
fn single_item_checks_precede_writes_and_empty_steps_observe_cancel_first() {
    let source=Source::new(1,&[0],&[0],CancellationToken::empty()).unwrap();
    let mut s=[71]; let mut t=[]; let mut o=[0,0]; let mut cursor=0;
    assert_eq!(copy_count_step(&source,&mut s,&mut t,&mut o,&mut cursor,CancellationToken::empty()),Err(Error::new(ErrorCode::InternalInvariantViolation)));
    assert_eq!(s,[71]); assert_eq!(o,[0,0]); assert_eq!(cursor,0);
    let mut out=[99]; let mut cursor=1;
    assert_eq!(reverse_scatter_step(&[0],&mut o,&mut out,&mut cursor,CancellationToken::empty()),Err(Error::new(ErrorCode::InternalInvariantViolation)));
    assert_eq!(out,[99]); assert_eq!(o,[0,0]); assert_eq!(cursor,1);
    let state=CancellationState::new(); state.request_cancel();
    let empty=Source::new(0,&[],&[],CancellationToken::empty()).unwrap();
    let mut cursor=0; let mut sum=0;
    assert_eq!(copy_count_step(&empty,&mut [],&mut [],&mut [0],&mut cursor,state.token()),Err(Error::new(ErrorCode::Cancelled)));
    assert_eq!(prefix_step(&mut [0],0,&mut cursor,&mut sum,state.token()),Err(Error::new(ErrorCode::Cancelled)));
    assert_eq!(reverse_scatter_step(&[],&mut [0],&mut [],&mut cursor,state.token()),Err(Error::new(ErrorCode::Cancelled)));
    assert_eq!(restore_step(&mut [0],0,&mut cursor,state.token()),Err(Error::new(ErrorCode::Cancelled)));
}
