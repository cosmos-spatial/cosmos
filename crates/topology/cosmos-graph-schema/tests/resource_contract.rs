//! 完整宿主费用的独立 u128 参考及实际单 owner 失败后封账证据。

use core::mem::size_of;
use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode, Result};
use cosmos_graph_schema::{DirectedGraphSource, TopologyCsrCandidateView, VertexKind, EdgeKind, directed_topology_schema_control_cost};
use cosmos_index::u64_schema_support_costs;
use cosmos_memory::{BufferLayout, Building, LoanBuffer};
use cosmos_runtime::{BudgetedBuffer, LedgerSnapshot, LedgerState, ResourceLedger, resource_entry_control_cost, two_buffer_control_cost};

mod support;
use support::{cost, host::schema_round_trip, copy::copy_fixture_step};

fn s<T>() -> u128 { size_of::<T>() as u128 }
fn control() -> u64 {
    let groups = [two_buffer_control_cost::<u64>().unwrap(),resource_entry_control_cost::<u64>().unwrap(),
        directed_topology_schema_control_cost().unwrap(),cost::HOST_K.unwrap(),cost::HOST_Q.unwrap()];
    cost::HOST_C_OUTER.unwrap()+groups.into_iter().max().unwrap()
}
fn assert_clean(snapshot: LedgerSnapshot, borrowed: u64, payload: u64, shortfall: u64, acquired: bool) {
    let initial = borrowed+control();
    assert_eq!(snapshot.state,LedgerState::Sealed);
    assert_eq!(snapshot.exit,control()); assert_eq!(snapshot.used,snapshot.exit);
    assert_eq!(snapshot.pending,0); assert_eq!(snapshot.borrowed,borrowed);
    assert_eq!(snapshot.limit,initial+payload);
    assert_eq!(snapshot.reserved,snapshot.limit-shortfall);
    assert_eq!(snapshot.high_water,initial+if acquired { payload } else { 0 });
    assert!(snapshot.borrowed+snapshot.used+snapshot.pending <= snapshot.high_water);
    assert!(snapshot.high_water <= snapshot.reserved && snapshot.reserved <= snapshot.limit);
}

#[test]
fn independent_u128_complete_host_slots_maxima_and_failure_propagation() {
    type Source = DirectedGraphSource<'static>;
    type View = TopologyCsrCandidateView<'static,'static,'static>;
    type Allocation = BufferLayout<u64>;
    type Owner = BudgetedBuffer<'static,u64,Building>;
    let parameters = 2*s::<u64>()+3*s::<&[u64]>()+s::<CancellationToken<'_>>();
    let numeric = 18*s::<u64>()+4*s::<usize>()+s::<bool>()+s::<Option<u64>>()+s::<Result<u64>>();
    let planning = s::<Error>()+s::<Result<Allocation>>()+s::<Allocation>()+s::<Result<ResourceLedger>>()+s::<ResourceLedger>();
    let outcome = 2*s::<Result<()>>()+s::<LedgerSnapshot>()+s::<cost::Outcome>()+s::<Error>()+s::<Result<cost::Outcome>>();
    let out = parameters+numeric+planning+outcome;
    let run_parameters = s::<u64>()+3*s::<&[u64]>()+s::<Allocation>()+s::<&ResourceLedger>()+s::<CancellationToken<'_>>();
    let run_source = s::<Result<Source>>()+s::<Source>();
    let run_owner = s::<Result<Owner>>()+s::<Owner>()+s::<LoanBuffer<'_,u64>>();
    let run_view = s::<Result<()>>()+s::<&[u64]>()+s::<Result<View>>()+s::<View>()+s::<Result<()>>();
    let run = run_parameters+run_source+run_owner+run_view+s::<Error>()+s::<Result<()>>();
    let copy_parameters = s::<&[u64]>()+s::<&mut LoanBuffer<'_,u64>>()+s::<CancellationToken<'_>>();
    let copy_loop = copy_parameters+s::<Result<bool>>()+s::<bool>()+s::<Error>()+s::<Result<()>>();
    let copy_step = copy_parameters+5*s::<usize>()+5*s::<bool>()+s::<Option<&u64>>()+s::<u64>()
        +s::<Result<()>>()+s::<Error>()+s::<Result<bool>>();
    let probe = s::<&Source>()+s::<&View>()+s::<Result<()>>()+s::<Result<u64>>()+s::<u64>()+s::<Error>()+s::<Result<()>>();
    for (name,actual,expected) in [("out",cost::h_out(),out),("run",cost::h_run(),run),
        ("copy_loop",cost::h_copy_loop(),copy_loop),("copy_step",cost::h_copy_step(),copy_step),("probe",cost::h_probe(),probe)] {
        assert_eq!(u128::from(actual.unwrap()),expected,"完整父帧 {name}");
    }
    let outer = out+run+(copy_loop+copy_step).max(probe);
    assert_eq!(u128::from(cost::HOST_C_OUTER.unwrap()),outer);
    let low = u64_schema_support_costs::<VertexKind,EdgeKind>().unwrap();
    let k = u128::from(low.scalar).max(u128::from(low.layout)).max(u128::from(low.loan));
    let q = u128::from(low.two_buffer_cost_query);
    assert_eq!(u128::from(cost::HOST_K.unwrap()),k);
    assert_eq!(u128::from(cost::HOST_Q.unwrap()),q);
    let child = u128::from(two_buffer_control_cost::<u64>().unwrap()).max(u128::from(resource_entry_control_cost::<u64>().unwrap()))
        .max(u128::from(directed_topology_schema_control_cost().unwrap())).max(k).max(q);
    assert_eq!(u128::from(control()),outer+child);
    assert_eq!(cost::outer_from(Some(1),Some(1),Some(100),Some(100),None),None,"非主导probe未知也拒绝完整外层");
    assert_eq!(cost::outer_from(Some(u64::MAX),Some(1),Some(0),Some(0),Some(0)),None);
    assert_eq!(cost::sum(&[(2,Some(u64::MAX))]),None);
    assert_eq!(cost::sum(&[(0,None)]),None);
    assert_eq!(cost::maximum(&[Some(999),None,Some(1)]),None);
    println!("H_out={out} H_run={run} H_copy_loop={copy_loop} H_copy_step={copy_step} H_probe={probe}; C_outer={outer} K={k} Q={q} child={child} E={}",control());
}

#[test]
fn actual_single_owner_success_bad_candidate_shortfall_and_cancel_all_seal() {
    let sources = [0,0,2,2];
    let targets = [1,1,2,0];
    let words = [4,4,0,0,2,2,1,1,2,0,0,2,2,4,4,0,1,2,3];
    let (result,snapshot) = schema_round_trip(4,&sources,&targets,&words,0,CancellationToken::empty()).unwrap();
    result.unwrap(); assert_clean(snapshot,216,152,0,true);
    let bad_header = [4,5,0,0,2,2,1,1,2,0,0,2,2,4,4,0,1,2,3];
    let (result,snapshot) = schema_round_trip(4,&sources,&targets,&bad_header,0,CancellationToken::empty()).unwrap();
    assert_eq!(result.unwrap_err(),Error::new(ErrorCode::CandidateRejected)); assert_clean(snapshot,216,152,0,true);
    let (result,snapshot) = schema_round_trip(4,&sources,&targets,&words[..18],0,CancellationToken::empty()).unwrap();
    assert_eq!(result.unwrap_err(),Error::new(ErrorCode::CandidateRejected)); assert_clean(snapshot,208,144,0,true);
    let (result,snapshot) = schema_round_trip(4,&sources,&targets,&words,1,CancellationToken::empty()).unwrap();
    assert_eq!(result.unwrap_err(),Error::new(ErrorCode::BudgetExceeded)); assert_clean(snapshot,216,152,1,false);
    assert_eq!(schema_round_trip(4,&sources,&targets,&words,153,CancellationToken::empty()).err().unwrap(),Error::new(ErrorCode::BudgetExceeded));
    assert_eq!(schema_round_trip(4,&sources,&targets,&words,u64::MAX,CancellationToken::empty()).err().unwrap(),Error::new(ErrorCode::RepresentationCapacityExceeded));
    let state = CancellationState::new(); state.request_cancel();
    let (result,snapshot) = schema_round_trip(4,&sources,&targets,&words,0,state.token()).unwrap();
    assert_eq!(result.unwrap_err(),Error::new(ErrorCode::Cancelled)); assert_clean(snapshot,216,152,0,false);
    let (result,snapshot) = schema_round_trip(4,&sources,&targets,&words,1,state.token()).unwrap();
    assert_eq!(result.unwrap_err(),Error::new(ErrorCode::Cancelled),"Source先于真实申请，仍观察取消"); assert_clean(snapshot,216,152,1,false);
    let (result,snapshot) = schema_round_trip(0,&[],&[],&[0,0,0],0,CancellationToken::empty()).unwrap();
    result.unwrap(); assert_clean(snapshot,24,24,0,true);
    assert_eq!(sources,[0,0,2,2]); assert_eq!(targets,[1,1,2,0]);
    println!("真实单owner: B=216 payload=152 E={} H_success={}; 错候选保持峰值，取消/预算拒绝不取得owner；均Sealed U=E P=0",control(),216+control()+152);
}

#[test]
fn actual_owned_copy_cancel_keeps_prefix_and_high_water_until_release_then_seal() {
    // 此驱动位于受控 helper 之外，只验证已计入 E 的 copy_step 子链及真实释放。
    let words = [7;257];
    let payload = 257*8;
    let ledger = ResourceLedger::new(payload,control(),payload+control()+payload,payload+control()+payload).unwrap();
    {
        let mut owner = BudgetedBuffer::try_allocate(&ledger,BufferLayout::for_capacity(257).unwrap()).unwrap();
        {
            let mut loan = owner.loan();
            let state = CancellationState::new();
            assert!(!copy_fixture_step(&words,&mut loan,state.token()).unwrap());
            assert_eq!(loan.len(),256); assert_eq!(loan.as_slice(),&[7;256]);
            state.request_cancel();
            assert_eq!(copy_fixture_step(&words,&mut loan,state.token()).unwrap_err(),Error::new(ErrorCode::Cancelled));
            assert_eq!(loan.len(),256); assert_eq!(loan.as_slice(),&[7;256]);
        }
        let live = ledger.snapshot();
        assert_eq!(live.used,control()+payload); assert_eq!(live.pending,0);
        assert_eq!(live.high_water,payload+control()+payload);
    }
    ledger.seal().unwrap();
    assert_clean(ledger.snapshot(),payload,payload,0,true);
}
