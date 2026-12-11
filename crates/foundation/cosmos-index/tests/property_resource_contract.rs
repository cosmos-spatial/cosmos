//! 完整三owner外层、封账及独立u128保留帧；断言在受控消费者之外。

use core::mem::size_of;
use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode, Result};
use cosmos_index::{Domain, PermutationView, Position, U64KeySource, U64PropertyView, u64_property_control_cost};
use cosmos_memory::{BufferLayout, Building, LoanBuffer};
use cosmos_runtime::{BudgetedBuffer, LedgerSnapshot, LedgerState, ResourceLedger, resource_entry_control_cost, two_buffer_control_cost};

mod property_support;
use property_support::{cost,host::property_round_trip};
struct Kind;
fn s<T>() -> u128 { size_of::<T>() as u128 }
fn control() -> u64 {
    two_buffer_control_cost::<u64>().unwrap()+two_buffer_control_cost::<u8>().unwrap()
        +resource_entry_control_cost::<u64>().unwrap()+resource_entry_control_cost::<u8>().unwrap()
        +u64_property_control_cost::<Kind>().unwrap()+const { cost::outer::<Kind>().unwrap() }
}
fn clean(snapshot: LedgerSnapshot, borrowed: u64, high_water: u64) {
    assert_eq!(snapshot.state,LedgerState::Sealed); assert_eq!(snapshot.used,control());
    assert_eq!(snapshot.exit,control()); assert_eq!(snapshot.pending,0);
    assert_eq!(snapshot.borrowed,borrowed); assert_eq!(snapshot.high_water,high_water);
}

#[test]
fn independent_u128_complete_outer_and_composition_boundaries() {
    type P = U64PropertyView<'static,'static,Kind>;
    type M = PermutationView<'static,'static,'static,'static,Kind>;
    type O64 = BudgetedBuffer<'static,u64,Building>;
    type O8 = BudgetedBuffer<'static,u8,Building>;
    let parameters = 2*s::<&[u64]>()+s::<u64>()+s::<CancellationToken<'_>>();
    let source = s::<Result<U64KeySource<'_,Kind>>>()+s::<U64KeySource<'_,Kind>>()+s::<Domain<Kind>>();
    let layouts = s::<Result<BufferLayout<u64>>>()+s::<BufferLayout<u64>>()
        +s::<Result<BufferLayout<u8>>>()+s::<BufferLayout<u8>>();
    let numeric = 2*s::<usize>()+23*s::<u64>()+s::<bool>()+s::<Option<u64>>()+s::<Result<u64>>();
    let ledger = s::<Result<ResourceLedger>>()+s::<ResourceLedger>();
    let close = 2*s::<Result<()>>()+s::<LedgerSnapshot>()+s::<cost::Out>()+s::<Result<cost::Out>>();
    let plan = parameters+source+layouts+numeric+ledger+close+2*s::<Error>();
    let helper_parameters = s::<&U64KeySource<'_,Kind>>()+s::<&Domain<Kind>>()+s::<&[u64]>()
        +s::<BufferLayout<u64>>()+s::<BufferLayout<u8>>()+s::<&ResourceLedger>()+s::<CancellationToken<'_>>();
    let owners = 2*s::<O64>()+s::<O8>()+s::<Result<O64>>()+s::<Result<O8>>();
    let loans = 2*s::<LoanBuffer<'_,u64>>()+s::<LoanBuffer<'_,u8>>();
    let views = 2*s::<P>()+s::<Result<P>>()+s::<M>()+s::<Result<M>>();
    let query = 2*s::<u64>()+s::<bool>()+s::<Result<Position<'_,Kind>>>()+s::<Position<'_,Kind>>()+s::<Result<u64>>();
    let run = helper_parameters+owners+loans+views+query+s::<Result<()>>()+s::<Error>();
    assert_eq!(u128::from(const { cost::plan::<Kind>().unwrap() }),plan);
    assert_eq!(u128::from(const { cost::run::<Kind>().unwrap() }),run);
    assert_eq!(u128::from(const { cost::outer::<Kind>().unwrap() }),plan+run);
    assert_eq!(u128::from(control()),u128::from(two_buffer_control_cost::<u64>().unwrap())
        +u128::from(two_buffer_control_cost::<u8>().unwrap())+u128::from(resource_entry_control_cost::<u64>().unwrap())
        +u128::from(resource_entry_control_cost::<u8>().unwrap())+u128::from(u64_property_control_cost::<Kind>().unwrap())+plan+run);
    assert_eq!(cost::sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);
    assert_eq!(cost::sum(&[(2,Some(u64::MAX))]),None); assert_eq!(cost::sum(&[(0,None)]),None);
    assert_eq!(cost::sum(&[(1,Some(u64::MAX)),(1,Some(0))]),Some(u64::MAX));
    assert_eq!(cosmos_foundation::checked::checked_sub(0,1),None);
    assert_eq!(cosmos_foundation::checked::checked_sub(u64::MAX,0),Some(u64::MAX));
    println!("E64={} E8={} C03E64={} C03E8={} C05C2={} H_plan={plan} H_run={run} C_outer={} E={}",
        two_buffer_control_cost::<u64>().unwrap(),two_buffer_control_cost::<u8>().unwrap(),
        resource_entry_control_cost::<u64>().unwrap(),resource_entry_control_cost::<u8>().unwrap(),
        u64_property_control_cost::<Kind>().unwrap(),plan+run,control());
}

#[test]
fn three_owners_success_empty_and_last_target_budget_rejection() {
    let values = [0,7,u64::MAX,11]; let order = [2,0,3,1];
    let limit = 64+control()+65;
    let (result,snapshot) = property_round_trip::<Kind>(&values,&order,0,CancellationToken::empty()).unwrap();
    result.unwrap(); clean(snapshot,64,limit);
    let (result,snapshot) = property_round_trip::<Kind>(&values,&order,1,CancellationToken::empty()).unwrap();
    assert_eq!(result.unwrap_err(),Error::new(ErrorCode::BudgetExceeded));
    clean(snapshot,64,limit-32); // inverse32和marks1已取得，最后target32预算拒绝。
    assert_eq!(property_round_trip::<Kind>(&values,&order,66,CancellationToken::empty()).err().unwrap(),Error::new(ErrorCode::BudgetExceeded));
    assert_eq!(property_round_trip::<Kind>(&values,&order,u64::MAX,CancellationToken::empty()).err().unwrap(),Error::new(ErrorCode::RepresentationCapacityExceeded));
    let empty_values: [u64;0] = []; let empty_order: [u64;0] = [];
    let (result,snapshot) = property_round_trip::<Kind>(&empty_values,&empty_order,0,CancellationToken::empty()).unwrap();
    result.unwrap(); clean(snapshot,0,control());
    assert_eq!(values,[0,7,u64::MAX,11]); assert_eq!(order,[2,0,3,1]);
    println!("真实三owner B=64 payload=65 E={} H={limit}; 最后target预算拒绝H={}",control(),limit-32);
}

#[test]
fn candidate_cancel_and_retry_exit_owners_before_seal() {
    let values = [0,7,u64::MAX,11]; let bad_order = [2,0,3,3];
    let limit = 64+control()+65;
    let (result,snapshot) = property_round_trip::<Kind>(&values,&bad_order,0,CancellationToken::empty()).unwrap();
    assert_eq!(result.unwrap_err(),Error::new(ErrorCode::CandidateRejected)); clean(snapshot,64,limit);
    let order = [2,0,3,1]; let state = CancellationState::new(); state.request_cancel();
    let (result,snapshot) = property_round_trip::<Kind>(&values,&order,0,state.token()).unwrap();
    assert_eq!(result.unwrap_err(),Error::new(ErrorCode::Cancelled)); clean(snapshot,64,limit);
    let (result,snapshot) = property_round_trip::<Kind>(&values,&order,1,state.token()).unwrap();
    assert_eq!(result.unwrap_err(),Error::new(ErrorCode::BudgetExceeded)); clean(snapshot,64,limit-32);
    let (result,snapshot) = property_round_trip::<Kind>(&values,&order,0,CancellationToken::empty()).unwrap();
    result.unwrap(); clean(snapshot,64,limit);
    assert_eq!(property_round_trip::<Kind>(&values,&order[..3],0,CancellationToken::empty()).err().unwrap(),Error::new(ErrorCode::CandidateRejected));
    assert_eq!(bad_order,[2,0,3,3]);
}
