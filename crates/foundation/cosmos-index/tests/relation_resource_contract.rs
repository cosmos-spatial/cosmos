//! 完整外层/真实单owner闭环及独立u128保留帧，断言只在受控宿主之外。

use core::mem::size_of;
use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode, Result};
use cosmos_index::{Domain, Position, RelationView, relation_control_cost};
use cosmos_memory::{BufferLayout, LoanBuffer};
use cosmos_runtime::{LedgerSnapshot, LedgerState, ResourceLedger, resource_entry_control_cost, two_buffer_control_cost};

mod relation_support;
use relation_support::{cost, host::relation_round_trip};

struct Source;
struct Target;
fn s<T>() -> u128 { size_of::<T>() as u128 }

fn control() -> u64 {
    2*two_buffer_control_cost::<u64>().unwrap()+resource_entry_control_cost::<u64>().unwrap()
        +relation_control_cost::<Source,Target>().unwrap()+const { cost::outer::<Source,Target>().unwrap() }
}

fn assert_clean(snapshot: LedgerSnapshot, borrowed: u64, high_water: u64) {
    assert_eq!(snapshot.state,LedgerState::Sealed);
    assert_eq!(snapshot.exit,control()); assert_eq!(snapshot.used,control());
    assert_eq!(snapshot.pending,0); assert_eq!(snapshot.borrowed,borrowed);
    assert_eq!(snapshot.high_water,high_water);
}

#[test]
fn independent_u128_complete_outer_slots_and_checked_composition() {
    type V = RelationView<'static,'static,'static,'static,Source,Target>;
    let parameters = 2*s::<&[u64]>()+2*s::<u64>()+s::<CancellationToken<'_>>();
    let objects = s::<Domain<Source>>()+s::<Domain<Target>>()+s::<BufferLayout<u64>>();
    let numeric = 3*s::<usize>()+17*s::<u64>()+s::<Option<u64>>()+s::<Result<u64>>();
    let results = s::<Result<BufferLayout<u64>>>()+s::<Result<ResourceLedger>>()
        +2*s::<Result<()>>()+s::<LedgerSnapshot>()+s::<cost::Out>()+s::<Result<cost::Out>>();
    let plan = parameters+objects+numeric+results+2*s::<Error>();
    let helper_parameters = s::<&Domain<Source>>()+s::<&Domain<Target>>()+2*s::<&[u64]>()
        +s::<BufferLayout<u64>>()+s::<CancellationToken<'_>>();
    let helper_views = s::<LoanBuffer<'_,u64>>()+s::<Result<&[u64]>>()+s::<&[u64]>()+s::<Result<V>>()+s::<V>();
    let helper_queries = 3*s::<u64>()+2*s::<bool>()+s::<Result<Position<'_,Source>>>()+s::<Position<'_,Source>>()
        +s::<Result<Position<'_,Target>>>()+s::<Position<'_,Target>>()+s::<Result<u64>>();
    let run = helper_parameters+helper_views+helper_queries+s::<Result<()>>()+s::<Error>();
    assert_eq!(u128::from(const { cost::plan::<Source,Target>().unwrap() }),plan);
    assert_eq!(u128::from(const { cost::run::<Source,Target>().unwrap() }),run);
    assert_eq!(u128::from(const { cost::outer::<Source,Target>().unwrap() }),plan+run);
    assert_eq!(u128::from(control()),2*u128::from(two_buffer_control_cost::<u64>().unwrap())
        +u128::from(resource_entry_control_cost::<u64>().unwrap())+u128::from(relation_control_cost::<Source,Target>().unwrap())+plan+run);
    assert_eq!(cost::sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);
    assert_eq!(cost::sum(&[(2,Some(u64::MAX))]),None);
    assert_eq!(cost::sum(&[(0,None)]),None,"乘零也不可吞未知子项");
    assert_eq!(cost::sum(&[(1,Some(u64::MAX)),(1,Some(0))]),Some(u64::MAX));
    println!("E03B={} C03E={} C05C1={} H_plan={plan} H_run={run} C_outer={} E_total={}",
        two_buffer_control_cost::<u64>().unwrap(),resource_entry_control_cost::<u64>().unwrap(),
        relation_control_cost::<Source,Target>().unwrap(),plan+run,control());
}

#[test]
fn complete_single_owner_success_empty_and_exact_budget_rejection() {
    let rows = [2,0,3];
    let targets = [4,1,4,0,2];
    let borrowed = 64;
    let payload = 32;
    let limit = borrowed+control()+payload;
    let (result,snapshot) = relation_round_trip::<Source,Target>(&rows,&targets,5,0,CancellationToken::empty()).unwrap();
    result.unwrap(); assert_clean(snapshot,borrowed,limit);
    let (result,snapshot) = relation_round_trip::<Source,Target>(&rows,&targets,5,1,CancellationToken::empty()).unwrap();
    assert_eq!(result.unwrap_err(),Error::new(ErrorCode::BudgetExceeded));
    assert_clean(snapshot,borrowed,limit-payload);
    assert_eq!(relation_round_trip::<Source,Target>(&rows,&targets,5,payload+1,CancellationToken::empty()).err().unwrap(),Error::new(ErrorCode::BudgetExceeded));
    assert_eq!(relation_round_trip::<Source,Target>(&rows,&targets,5,u64::MAX,CancellationToken::empty()).err().unwrap(),Error::new(ErrorCode::RepresentationCapacityExceeded));
    let empty_rows: [u64;0] = [];
    let empty_targets: [u64;0] = [];
    let (result,snapshot) = relation_round_trip::<Source,Target>(&empty_rows,&empty_targets,3,0,CancellationToken::empty()).unwrap();
    result.unwrap(); assert_clean(snapshot,0,control()+8);
    assert_eq!(rows,[2,0,3]); assert_eq!(targets,[4,1,4,0,2]);
    println!("实际单owner: B={borrowed} payload={payload} E={} H={limit}；成功与预算拒绝退出后均Sealed/U=E/P=0",control());
}

#[test]
fn candidate_cancel_and_prefix_overflow_seal_after_actual_owner_exit() {
    let rows = [2,0,3];
    let bad_targets = [5,1,4,0,2];
    let limit = 64+control()+32;
    let (result,snapshot) = relation_round_trip::<Source,Target>(&rows,&bad_targets,5,0,CancellationToken::empty()).unwrap();
    assert_eq!(result.unwrap_err(),Error::new(ErrorCode::CandidateRejected)); assert_clean(snapshot,64,limit);
    let state = CancellationState::new(); state.request_cancel();
    let targets = [4,1,4,0,2];
    let (result,snapshot) = relation_round_trip::<Source,Target>(&rows,&targets,5,0,state.token()).unwrap();
    assert_eq!(result.unwrap_err(),Error::new(ErrorCode::Cancelled)); assert_clean(snapshot,64,limit);
    let (result,snapshot) = relation_round_trip::<Source,Target>(&rows,&targets,5,1,state.token()).unwrap();
    assert_eq!(result.unwrap_err(),Error::new(ErrorCode::BudgetExceeded)); assert_clean(snapshot,64,limit-32);
    let overflow_rows = [u64::MAX,1];
    let no_targets: [u64;0] = [];
    let (result,snapshot) = relation_round_trip::<Source,Target>(&overflow_rows,&no_targets,u64::MAX,0,CancellationToken::empty()).unwrap();
    assert_eq!(result.unwrap_err(),Error::new(ErrorCode::RepresentationCapacityExceeded));
    assert_clean(snapshot,16,16+control()+24);
    let (result,snapshot) = relation_round_trip::<Source,Target>(&rows,&targets,5,0,CancellationToken::empty()).unwrap();
    result.unwrap(); assert_clean(snapshot,64,limit);
    assert_eq!(bad_targets,[5,1,4,0,2]); assert_eq!(overflow_rows,[u64::MAX,1]);
}
