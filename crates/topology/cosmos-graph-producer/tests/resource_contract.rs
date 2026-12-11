//! 完整宿主的独立费用与真实取得、失败、冻结、释放后封账。

use core::mem::size_of;
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result};
use cosmos_graph_schema::{DirectedGraphSource,DirectedTopologyCsrLayout,VertexKind,EdgeKind};
use cosmos_graph_producer::directed_topology_producer_control_cost;
use cosmos_index::u64_schema_support_costs;
use cosmos_memory::{BufferLayout,Building,Frozen,LoanBuffer};
use cosmos_runtime::{BudgetedBuffer,LedgerSnapshot,LedgerState,ResourceLedger,resource_entry_control_cost,two_buffer_control_cost};

mod support;
use support::{cost,host::producer_round_trip};

fn s<T>() -> u128 { size_of::<T>() as u128 }
fn control() -> u64 {
    cost::HOST_PARENT.unwrap()+[
        two_buffer_control_cost::<u64>().unwrap(),resource_entry_control_cost::<u64>().unwrap(),
        directed_topology_producer_control_cost().unwrap(),cost::HOST_K.unwrap(),cost::HOST_Q.unwrap(),
    ].into_iter().max().unwrap()
}
fn assert_clean(snapshot: LedgerSnapshot,borrowed: u64,payload: u64,shortfall: u64,acquired: bool) {
    let initial=borrowed+control();
    assert_eq!(snapshot.state,LedgerState::Sealed);
    assert_eq!(snapshot.pending,0); assert_eq!(snapshot.used,snapshot.exit); assert_eq!(snapshot.exit,control());
    assert_eq!(snapshot.borrowed,borrowed); assert_eq!(snapshot.limit,initial+payload);
    assert_eq!(snapshot.reserved,snapshot.limit-shortfall);
    assert_eq!(snapshot.high_water,initial+if acquired {payload} else {0});
    assert!(snapshot.borrowed+snapshot.used+snapshot.pending<=snapshot.high_water);
    assert!(snapshot.high_water<=snapshot.reserved && snapshot.reserved<=snapshot.limit);
}

#[test]
fn independent_u128_host_full_results_freeze_failure_owner_and_drop_chain() {
    type Source=DirectedGraphSource<'static>;
    type Layout=DirectedTopologyCsrLayout;
    type Bld=BudgetedBuffer<'static,u64,Building>;
    type Frz=BudgetedBuffer<'static,u64,Frozen>;
    type Failure=(Error,Bld);
    type FreezeResult=core::result::Result<Frz,Failure>;
    let out_parameters=2*s::<u64>()+2*s::<&[u64]>()+s::<CancellationToken<'_>>();
    let out_numbers=3*s::<usize>()+16*s::<u64>()+s::<Option<u64>>()+s::<Result<u64>>()+s::<bool>()+s::<Error>();
    let out_objects=s::<Result<Layout>>()+s::<Layout>()+s::<BufferLayout<u64>>()
        +s::<Result<ResourceLedger>>()+s::<ResourceLedger>()+2*s::<Result<()>>()+s::<LedgerSnapshot>()+s::<cost::Outcome>();
    let out=out_parameters+out_numbers+out_objects+s::<Result<cost::Outcome>>()+s::<Error>();
    let run_parameters=s::<u64>()+2*s::<&[u64]>()+s::<Layout>()+s::<&ResourceLedger>()+s::<CancellationToken<'_>>();
    let run_source=s::<Result<Source>>()+s::<Source>()+s::<BufferLayout<u64>>()+s::<usize>();
    let run_build=s::<Result<Bld>>()+s::<Bld>()+s::<LoanBuffer<'_,u64>>()+s::<Result<()>>();
    let run_freeze=s::<FreezeResult>()+2*s::<Frz>()+s::<Failure>()+s::<Error>()+s::<Bld>();
    let run=run_parameters+run_source+run_build+run_freeze+s::<Result<()>>()+s::<Error>();
    let drop_owner=s::<Bld>()+s::<()>();
    assert_eq!(cost::h_out().map(u128::from),Some(out));
    assert_eq!(cost::h_run().map(u128::from),Some(run));
    assert_eq!(cost::h_drop().map(u128::from),Some(drop_owner));
    let parent=out+run+drop_owner;
    assert_eq!(cost::HOST_PARENT.map(u128::from),Some(parent));
    let low=u64_schema_support_costs::<VertexKind,EdgeKind>().unwrap();
    let k=u128::from(low.scalar).max(u128::from(low.layout)); let q=u128::from(low.two_buffer_cost_query);
    assert_eq!(cost::HOST_K.map(u128::from),Some(k)); assert_eq!(cost::HOST_Q.map(u128::from),Some(q));
    let child=u128::from(two_buffer_control_cost::<u64>().unwrap()).max(u128::from(resource_entry_control_cost::<u64>().unwrap()))
        .max(u128::from(directed_topology_producer_control_cost().unwrap())).max(k).max(q);
    assert_eq!(u128::from(control()),parent+child);
    assert_eq!(cost::parent_from(Some(999),Some(888),None),None);
    assert_eq!(cost::parent_from(Some(u64::MAX),Some(1),Some(0)),None);
    assert_eq!(cost::sum(&[(2,Some(u64::MAX))]),None); assert_eq!(cost::sum(&[(0,None)]),None);
    assert_eq!(cost::maximum(&[Some(999),None,Some(1)]),None);
    println!("Hout={out}; Hrun={run}; Hdrop={drop_owner}; HOST_PARENT={parent}; K={k}; Q={q}; child={child}; E={}",control());
}

#[test]
fn real_single_owner_success_source_error_cancel_and_budget_rejection_seal_cleanly() {
    let sources=[2,0,2,2,0,3]; let targets=[2,1,2,4,1,0];
    let (business,snapshot)=producer_round_trip(6,&sources,&targets,0,CancellationToken::empty()).unwrap();
    assert_eq!(business,Ok(())); assert_clean(snapshot,96,216,0,true);
    println!("成功 B={} E={} H={} D=216",snapshot.borrowed,snapshot.exit,snapshot.high_water);
    let (business,snapshot)=producer_round_trip(6,&sources,&targets,1,CancellationToken::empty()).unwrap();
    assert_eq!(business,Err(Error::new(ErrorCode::BudgetExceeded))); assert_clean(snapshot,96,216,1,false);
    let state=CancellationState::new(); state.request_cancel();
    let (business,snapshot)=producer_round_trip(6,&sources,&targets,0,state.token()).unwrap();
    assert_eq!(business,Err(Error::new(ErrorCode::Cancelled))); assert_clean(snapshot,96,216,0,false);
    let (business,snapshot)=producer_round_trip(1,&[0,0],&[0],0,CancellationToken::empty()).unwrap();
    assert_eq!(business,Err(Error::new(ErrorCode::CandidateRejected))); assert_clean(snapshot,24,80,0,false);
    let (business,snapshot)=producer_round_trip(1,&[1],&[0],0,CancellationToken::empty()).unwrap();
    assert_eq!(business,Err(Error::new(ErrorCode::CandidateRejected))); assert_clean(snapshot,16,56,0,false);
    let (business,snapshot)=producer_round_trip(0,&[],&[],0,CancellationToken::empty()).unwrap();
    assert_eq!(business,Ok(())); assert_clean(snapshot,0,24,0,true);
}
