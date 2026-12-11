mod support;
use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_graph_schema::{DirectedGraphSource, DirectedTopologyCsrLayout};
use cosmos_graph_checker::{PreparedDirectedTopology, DirectedTopologyResult};
use cosmos_memory::{BufferLayout, SharedControlLayout};
use cosmos_runtime::{ResourceLedger, LedgerSnapshot, LedgerState};
use cosmos_graph_ops::{prepare_directed_topology_result, directed_topology_operation_control_cost};
use support::{graph_round_trip, cost::{self,Outcome}};
const EMPTY: CancellationToken<'static> = CancellationToken::empty();
type Src = DirectedGraphSource<'static>;
type L = DirectedTopologyCsrLayout;
type P = PreparedDirectedTopology<'static>;
type G = DirectedTopologyResult;
type GFR = core::result::Result<G,(Error,P)>;
fn s<T>() -> u128 { size_of::<T>() as u128 }

#[test]
fn independent_u128_all_host_slots_and_actual_plan() {
    let host = 2*s::<u64>()+2*s::<&[u64]>()+s::<CancellationToken<'_>>()+s::<Result<()>>()
        +s::<Error>()+3*s::<usize>()+s::<Option<u64>>()+s::<Result<u64>>()+14*s::<u64>()
        +s::<Result<Src>>()+s::<Src>()+s::<&Src>()+s::<Result<L>>()+s::<L>()+s::<&L>()
        +s::<BufferLayout<u64>>()+s::<&BufferLayout<u64>>()+s::<Result<SharedControlLayout<u64>>>()
        +s::<SharedControlLayout<u64>>()+s::<&SharedControlLayout<u64>>()+s::<Result<ResourceLedger>>()
        +s::<ResourceLedger>()+s::<&ResourceLedger>()+s::<Result<P>>()+s::<P>()+s::<GFR>()+s::<G>()
        +s::<(Error,P)>()+2*s::<Error>()+s::<P>()+s::<Result<G>>()+s::<&Result<G>>()
        +s::<Result<()>>()+s::<LedgerSnapshot>()+s::<Outcome>()+s::<Result<Outcome>>()+s::<Error>();
    let observe = s::<CancellationToken<'_>>()+s::<bool>()+s::<Error>()+s::<Result<()>>();
    let drop_source = s::<Src>()+s::<()>();
    assert_eq!(cost::host().unwrap() as u128,host);
    assert_eq!(cost::observe().unwrap() as u128,observe);
    assert_eq!(cost::drop_source().unwrap() as u128,drop_source);
    let parent = host+observe+drop_source;
    assert_eq!(cost::HOST_PARENT.unwrap() as u128,parent);
    let (outcome,snapshot) = graph_round_trip(4,&[2,0,2,2,0],&[2,1,2,0,0],0,EMPTY).unwrap();
    drop(outcome.unwrap());
    let ops = directed_topology_operation_control_cost().unwrap() as u128;
    assert_eq!(snapshot.exit as u128,parent+ops);
    assert_eq!(snapshot.borrowed,80);
    assert_eq!(snapshot.used,snapshot.exit+176+40);
    assert_eq!(snapshot.high_water,80+snapshot.exit+176+40);
    assert_eq!(snapshot.reserved,snapshot.limit);
    println!("host H={host} observe={observe} dropSource={drop_source} A_host={parent} C_ops={ops} E={} B=80 D=176 Q=40 L={} H={}",snapshot.exit,snapshot.limit,snapshot.high_water);
}

#[test]
fn exact_budget_and_two_distinct_shortfalls_have_real_terminal_snapshots() {
    let q = SharedControlLayout::<u64>::for_type().unwrap().allocation_bytes();
    for shortfall in [0,1,q+1] {
        let (outcome,snapshot) = graph_round_trip(4,&[2,0,2,2,0],&[2,1,2,0,0],shortfall,EMPTY).unwrap();
        assert_eq!(snapshot.pending,0);
        if shortfall == 0 {
            let result = outcome.unwrap();
            assert_eq!(snapshot.state,LedgerState::ClosedWithResult);
            assert_eq!(snapshot.used,snapshot.exit+176+q);
            assert_eq!(snapshot.high_water,snapshot.borrowed+snapshot.exit+176+q);
            assert_eq!(result.packed(),&[4,5,2,0,2,2,0,2,1,2,0,0,0,2,2,5,5,1,4,0,2,3]);
        } else {
            let error = match outcome { Err(error)=>error,Ok(_)=>panic!("预算应拒绝") };
            assert_eq!(error,Error::new(ErrorCode::BudgetExceeded));
            assert_eq!(snapshot.state,LedgerState::Sealed);
            assert_eq!(snapshot.used,snapshot.exit);
            let dynamic_high = if shortfall == 1 { 176 } else { 0 };
            assert_eq!(snapshot.high_water,snapshot.borrowed+snapshot.exit+dynamic_high);
        }
        println!("完整宿主 shortfall={shortfall} {snapshot:?}");
    }
}

#[test]
fn real_worker_producer_and_freeze_errors_release_original_building() {
    let sources: [u64;0] = []; let targets: [u64;0] = [];
    let source = DirectedGraphSource::new(1,&sources,&targets,EMPTY).unwrap();
    for (requested_n,bytes,expected_error) in [(0,24,ErrorCode::RepresentationCapacityExceeded),(2,40,ErrorCode::InternalInvariantViolation)] {
        let layout = DirectedTopologyCsrLayout::new(requested_n,0).unwrap();
        let e = directed_topology_operation_control_cost().unwrap();
        let q = SharedControlLayout::<u64>::for_type().unwrap().allocation_bytes();
        assert_eq!(layout.allocation_layout().allocation_bytes(),bytes);
        let limit = e+bytes+q;
        let ledger = ResourceLedger::new(0,e,limit,limit).unwrap();
        let error = match prepare_directed_topology_result(&source,layout,&ledger,EMPTY) {
            Err(error)=>error,Ok(_)=>panic!("真实请求差异必须走相应worker失败分支"),
        };
        assert_eq!(error,Error::new(expected_error));
        let snapshot = ledger.snapshot();
        assert_eq!(snapshot.state,LedgerState::Open);
        assert_eq!(snapshot.used,e); assert_eq!(snapshot.pending,0);
        assert_eq!(snapshot.high_water,e+bytes);
        ledger.seal().unwrap();
        assert_eq!(ledger.snapshot().state,LedgerState::Sealed);
        println!("TG01 actual n=1 m=0 request_n={requested_n} error={error:?} D={bytes} before_seal={snapshot:?}");
    }
}

#[test]
fn actual_host_parent_propagates_unknown_and_overflow() {
    let original = cost::parent_terms();
    for slot in 0..original.len() {
        let mut changed = original; changed[slot].1 = None;
        assert_eq!(cost::sum(&changed),None);
    }
    assert_eq!(cost::sum(&[(0,None)]),None);
    assert_eq!(cost::sum(&[(2,Some(u64::MAX))]),None);
    assert_eq!(cost::sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);
}
