//! 真实单 owner 宿主与独立 u128 父帧参考；测试驱动位于受控宿主之外。

use core::mem::size_of;
use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode, Result};
use cosmos_graph_schema::{DirectedGraphSource, VertexKind, EdgeKind};
use cosmos_graph_checker::{CheckedDirectedTopology, directed_topology_checker_control_cost};
use cosmos_index::u64_schema_support_costs;
use cosmos_memory::{BufferLayout, Building, Frozen, LoanBuffer};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger, LedgerSnapshot, LedgerState, resource_entry_control_cost};
mod support;
use support::{cost, host::checker_round_trip, copy::copy_step};

fn s<T>() -> u128 { size_of::<T>() as u128 }
fn frame(parameters:&[u128],locals:&[u128],returned:u128,fallible:bool)->u128 {
    parameters.iter().chain(locals).copied().sum::<u128>()+returned+if fallible { s::<Error>() } else { 0 }
}
fn control()->u64 {
    cost::HOST_PARENT.unwrap()+[directed_topology_checker_control_cost().unwrap(),resource_entry_control_cost::<u64>().unwrap(),cost::HOST_K.unwrap()].into_iter().max().unwrap()
}
fn assert_clean(snapshot:LedgerSnapshot,borrowed:u64,payload:u64,shortfall:u64,acquired:bool) {
    let e=control();
    assert_eq!(snapshot.state,LedgerState::Sealed); assert_eq!(snapshot.exit,e);
    assert_eq!(snapshot.used,e); assert_eq!(snapshot.pending,0); assert_eq!(snapshot.borrowed,borrowed);
    assert_eq!(snapshot.limit,borrowed+e+payload); assert_eq!(snapshot.reserved,snapshot.limit-shortfall);
    assert_eq!(snapshot.high_water,borrowed+e+if acquired {payload}else{0});
    assert!(snapshot.borrowed+snapshot.used+snapshot.pending<=snapshot.high_water);
    assert!(snapshot.high_water<=snapshot.reserved && snapshot.reserved<=snapshot.limit);
}

#[test]
fn independent_u128_all_host_slots_support_and_actual_unknown_aggregates() {
    type Src=DirectedGraphSource<'static>;
    type Bld=BudgetedBuffer<'static,u64,Building>;
    type F=BudgetedBuffer<'static,u64,Frozen>;
    type Ck=CheckedDirectedTopology<'static,'static,'static>;
    type CR=core::result::Result<Ck,(Error,F)>;
    type FR=core::result::Result<F,(Error,Bld)>;
    type Allocation=BufferLayout<u64>;
    let outer=frame(&[2*s::<u64>(),3*s::<&[u64]>(),s::<CancellationToken<'_>>()],
        &[s::<Result<()>>(),s::<Error>(),4*s::<usize>(),s::<Option<u64>>(),s::<Result<u64>>(),16*s::<u64>(),
          s::<Result<Allocation>>(),s::<Allocation>(),s::<&Allocation>(),s::<bool>(),s::<Result<ResourceLedger>>(),
          s::<ResourceLedger>(),s::<&ResourceLedger>(),2*s::<Result<()>>(),s::<LedgerSnapshot>(),s::<cost::Outcome>()],s::<Result<cost::Outcome>>(),true);
    let run=frame(&[s::<u64>(),3*s::<&[u64]>(),s::<Allocation>(),s::<&ResourceLedger>(),s::<CancellationToken<'_>>()],
        &[s::<Result<Src>>(),s::<Src>(),s::<Result<Bld>>(),s::<Bld>(),s::<&mut Bld>(),s::<LoanBuffer<'_,u64>>(),
          s::<&mut LoanBuffer<'_,u64>>(),s::<Result<()>>(),s::<usize>(),s::<FR>(),2*s::<F>(),s::<(Error,Bld)>(),
          s::<Error>(),s::<Bld>(),s::<&Src>(),s::<CR>(),2*s::<Ck>(),s::<(Error,F)>(),s::<Error>(),s::<F>(),s::<&Ck>(),
          s::<Result<&[u64]>>(),s::<&[u64]>(),s::<Result<u64>>(),s::<u64>(),s::<bool>()],s::<Result<()>>(),true);
    let copy=frame(&[s::<&[u64]>(),s::<&mut LoanBuffer<'_,u64>>(),s::<CancellationToken<'_>>()],
        &[s::<usize>(),s::<&mut usize>(),s::<&mut LoanBuffer<'_,u64>>(),s::<Result<bool>>(),s::<bool>()],s::<Result<()>>(),true);
    let copy_step=frame(&[s::<&[u64]>(),s::<&mut LoanBuffer<'_,u64>>(),s::<&mut usize>(),s::<CancellationToken<'_>>()],
        &[2*s::<Result<()>>(),5*s::<usize>(),4*s::<bool>(),s::<Result<u64>>(),s::<u64>(),s::<&mut LoanBuffer<'_,u64>>()],s::<Result<bool>>(),true);
    let read=frame(&[s::<&[u64]>(),s::<usize>()],&[s::<Option<&u64>>(),s::<u64>()],s::<Result<u64>>(),true);
    let observe=frame(&[s::<CancellationToken<'_>>()],&[s::<bool>()],s::<Result<()>>(),true);
    let drop_building=frame(&[s::<Bld>()],&[],s::<()>(),false);
    for (name,actual,expected) in [("outer",cost::h_outer(),outer),("run",cost::h_run(),run),
        ("copy",cost::h_copy(),copy),("copy_step",cost::h_copy_step(),copy_step),("read",cost::h_read(),read),
        ("observe",cost::h_observe(),observe),("drop_building",cost::h_drop_building(),drop_building)] {
        assert_eq!(actual.map(u128::from),Some(expected),"完整宿主帧{name}"); println!("Hhost_{name}={expected}");
    }
    let parent=outer+run+copy+copy_step+read+observe+drop_building;
    assert_eq!(cost::HOST_PARENT.map(u128::from),Some(parent));
    let low=u64_schema_support_costs::<VertexKind,EdgeKind>().unwrap();
    let k=[u128::from(low.scalar),u128::from(low.layout),u128::from(low.loan)].into_iter().max().unwrap();
    assert_eq!(cost::HOST_K.map(u128::from),Some(k));
    let child=[u128::from(directed_topology_checker_control_cost().unwrap()),u128::from(resource_entry_control_cost::<u64>().unwrap()),k].into_iter().max().unwrap();
    assert_eq!(u128::from(control()),parent+child);
    let complete=cost::parent_terms();
    for index in 0..complete.len() {
        let mut unknown=complete; unknown[index].1=None;
        assert_eq!(cost::sum(&unknown),None);
    }
    let mut overflow=complete; overflow[0].1=Some(u64::MAX);
    assert_eq!(cost::sum(&overflow),None);
    assert_eq!(cost::sum(&[(0,None)]),None); assert_eq!(cost::sum(&[(2,Some(u64::MAX))]),None);
    assert_eq!(cost::sum(&[(1,Some(u64::MAX)),(1,Some(0))]),Some(u64::MAX));
    assert_eq!(cost::maximum(&[Some(999),None,Some(1)]),None);
    println!("Hhost={parent}; Khost={k}; child={child}; E={}",control());
}

#[test]
fn actual_single_owner_success_rejection_shortfall_and_source_failure_seal() {
    let sources=[2,0,2,2,0,2]; let targets=[2,1,2,0,1,3];
    let good=[4,6,2,0,2,2,0,2,2,1,2,0,1,3,0,2,2,6,6,1,4,0,2,3,5];
    let borrowed=(sources.len()+targets.len()+good.len())as u64*8;
    let payload=good.len()as u64*8;
    let (result,snapshot)=checker_round_trip(4,&sources,&targets,&good,0,CancellationToken::empty()).unwrap();
    result.unwrap(); assert_clean(snapshot,borrowed,payload,0,true);
    let bad_header=[4,7,2,0,2,2,0,2,2,1,2,0,1,3,0,2,2,6,6,1,4,0,2,3,5];
    let (result,snapshot)=checker_round_trip(4,&sources,&targets,&bad_header,0,CancellationToken::empty()).unwrap();
    assert_eq!(result,Err(Error::new(ErrorCode::CandidateRejected))); assert_clean(snapshot,borrowed,payload,0,true);
    let (result,snapshot)=checker_round_trip(4,&sources,&targets,&good[..24],0,CancellationToken::empty()).unwrap();
    assert_eq!(result,Err(Error::new(ErrorCode::CandidateRejected))); assert_clean(snapshot,borrowed-8,payload-8,0,true);
    let (result,snapshot)=checker_round_trip(4,&sources,&targets,&good,1,CancellationToken::empty()).unwrap();
    assert_eq!(result,Err(Error::new(ErrorCode::BudgetExceeded))); assert_clean(snapshot,borrowed,payload,1,false);
    assert_eq!(checker_round_trip(4,&sources,&targets,&good,payload+1,CancellationToken::empty()).unwrap_err(),Error::new(ErrorCode::BudgetExceeded));
    assert_eq!(checker_round_trip(4,&sources,&targets,&good,u64::MAX,CancellationToken::empty()).unwrap_err(),Error::new(ErrorCode::RepresentationCapacityExceeded));
    let (result,snapshot)=checker_round_trip(1,&[1],&[0],&[1,1,1,0,0,1,0],0,CancellationToken::empty()).unwrap();
    assert_eq!(result,Err(Error::new(ErrorCode::CandidateRejected))); assert_clean(snapshot,72,56,0,false);
    let cancelled=CancellationState::new(); cancelled.request_cancel();
    assert_eq!(checker_round_trip(4,&sources,&targets,&good,0,cancelled.token()).unwrap_err(),Error::new(ErrorCode::Cancelled));
    println!("真实单owner B={borrowed} D={payload} E={}；成功/坏候选实际取得后释放，缺1预算拒绝；Sealed U=E P=0，H保留",control());
}

#[test]
fn actual_copy_step_cancel_reclaims_initialized_prefix_before_seal() {
    let words=[7u64;257];
    let payload=257*8;
    let ledger=ResourceLedger::new(payload,control(),payload+control()+payload,payload+control()+payload).unwrap();
    {
        let mut owner=BudgetedBuffer::try_allocate(&ledger,BufferLayout::for_capacity(257).unwrap()).unwrap();
        {
            let mut loan=owner.loan(); let mut next=0;
            let state=CancellationState::new();
            assert!(!copy_step(&words,&mut loan,&mut next,state.token()).unwrap());
            assert_eq!(next,256); assert_eq!(loan.as_slice(),&[7;256]);
            state.request_cancel();
            assert_eq!(copy_step(&words,&mut loan,&mut next,state.token()),Err(Error::new(ErrorCode::Cancelled)));
            assert_eq!(next,256); assert_eq!(loan.as_slice(),&[7;256]);
        }
        let live=ledger.snapshot();
        assert_eq!(live.used,control()+payload); assert_eq!(live.pending,0);
        assert_eq!(live.high_water,payload+control()+payload);
    }
    ledger.seal().unwrap(); assert_clean(ledger.snapshot(),payload,payload,0,true);
}
