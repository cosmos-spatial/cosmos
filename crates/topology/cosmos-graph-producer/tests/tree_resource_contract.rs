//! 完整真实单输入宿主：独立费用、实际冻结/释放后封账、预算与取消拒绝。

use core::mem::size_of;
use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode, Result};
use cosmos_graph_schema::SourceTreeLayout;
use cosmos_graph_producer::source_tree_producer_control_cost;
use cosmos_index::{U64KeySource, u64_schema_support_costs};
use cosmos_memory::{BufferLayout, Building, Frozen, LoanBuffer};
use cosmos_runtime::{BudgetedBuffer, LedgerSnapshot, LedgerState, ResourceLedger,
    resource_entry_control_cost, two_buffer_control_cost};

mod tree_support;
use tree_support::{cost, host::tree_producer_round_trip};

struct Kind;
fn s<T>() -> u128 { size_of::<T>() as u128 }
fn error(code: ErrorCode) -> Error { Error::new(code) }
fn control() -> u64 {
    cost::outer::<Kind>().unwrap()+[
        two_buffer_control_cost::<u64>().unwrap(),resource_entry_control_cost::<u64>().unwrap(),
        source_tree_producer_control_cost::<Kind>().unwrap(),cost::primitive::<Kind>().unwrap(),
        cost::query::<Kind>().unwrap(),
    ].into_iter().max().unwrap()
}
fn assert_clean(snapshot: LedgerSnapshot, borrowed: u64, payload: u64, shortfall: u64, acquired: bool) {
    let initial = borrowed+control();
    assert_eq!(snapshot.state,LedgerState::Sealed);
    assert_eq!(snapshot.pending,0);
    assert_eq!(snapshot.used,control());
    assert_eq!(snapshot.exit,control());
    assert_eq!(snapshot.borrowed,borrowed);
    assert_eq!(snapshot.limit,initial+payload);
    assert_eq!(snapshot.reserved,snapshot.limit-shortfall);
    assert_eq!(snapshot.high_water,initial+if acquired { payload } else { 0 });
    assert!(snapshot.borrowed+snapshot.used+snapshot.pending<=snapshot.high_water);
    assert!(snapshot.high_water<=snapshot.reserved && snapshot.reserved<=snapshot.limit);
}

#[test]
fn independent_u128_full_host_slots_including_15_u64_and_freeze_failure_tuple() {
    type Src = U64KeySource<'static,Kind>;
    type L = SourceTreeLayout;
    type X = BufferLayout<u64>;
    type Bld = BudgetedBuffer<'static,u64,Building>;
    type Frz = BudgetedBuffer<'static,u64,Frozen>;
    type Failure = (Error,Bld);
    type FreezeResult = core::result::Result<Frz,Failure>;
    let out_parameters = s::<&[u64]>()+s::<u64>()+s::<CancellationToken<'_>>();
    let out_numeric = 2*s::<usize>()+14*s::<u64>()+s::<bool>()+s::<Option<u64>>()+s::<Result<u64>>();
    let out_planning = s::<Error>()+s::<Result<L>>()+s::<L>()+s::<X>()+s::<Result<ResourceLedger>>()+s::<ResourceLedger>();
    let out_exit = 2*s::<Result<()>>()+s::<LedgerSnapshot>()+s::<cost::Outcome>()+s::<Error>()+s::<Result<cost::Outcome>>();
    let out = out_parameters+out_numeric+out_planning+out_exit;
    let run_parameters = s::<&[u64]>()+s::<L>()+s::<&ResourceLedger>()+s::<CancellationToken<'_>>();
    let run_source = s::<bool>()+s::<Result<Src>>()+s::<Src>()+s::<X>()+s::<usize>();
    let run_build = s::<Result<Bld>>()+s::<Bld>()+s::<LoanBuffer<'_,u64>>()+s::<Result<()>>();
    let run_freeze = s::<FreezeResult>()+s::<Frz>()+s::<Frz>()+s::<Failure>()+s::<Error>()+s::<Bld>();
    let run = run_parameters+run_source+run_build+run_freeze+s::<Error>()+s::<Result<()>>();
    let drop_owner = s::<Bld>()+s::<()>();
    assert_eq!(cost::h_out().map(u128::from),Some(out));
    assert_eq!(cost::h_run::<Kind>().map(u128::from),Some(run));
    assert_eq!(cost::h_drop().map(u128::from),Some(drop_owner));
    let parent = out+run+drop_owner;
    assert_eq!(cost::outer::<Kind>().map(u128::from),Some(parent));
    let low = u64_schema_support_costs::<Kind,Kind>().unwrap();
    let k = u128::from(low.scalar).max(u128::from(low.layout));
    let q = u128::from(low.two_buffer_cost_query);
    assert_eq!(cost::primitive::<Kind>().map(u128::from),Some(k));
    assert_eq!(cost::query::<Kind>().map(u128::from),Some(q));
    let e03b = two_buffer_control_cost::<u64>().unwrap();
    let c03e = resource_entry_control_cost::<u64>().unwrap();
    let c07b = source_tree_producer_control_cost::<Kind>().unwrap();
    let child = u128::from(e03b).max(u128::from(c03e)).max(u128::from(c07b)).max(k).max(q);
    assert_eq!(u128::from(control()),parent+child);
    println!("07B宿主 Hout={out} Hrun={run} Hdrop={drop_owner} Ahost={parent} E03B={e03b} C03E={c03e} C07B={c07b} Khost={k} Qhost={q} E={}",control());
}

#[test]
fn actual_host_const_unknown_non_dominant_unknown_zero_unknown_and_overflow() {
    const UNKNOWN: Option<u64> = cost::parent_from(cost::h_out(),cost::h_run::<Kind>(),None);
    const NON_DOMINANT: Option<u64> = cost::maximum(&[Some(999),None,Some(1)]);
    const ZERO_UNKNOWN: Option<u64> = cost::sum(&[(0,None)]);
    const PRODUCT_OVERFLOW: Option<u64> = cost::sum(&[(2,Some(u64::MAX))]);
    const SUM_OVERFLOW: Option<u64> = cost::sum(&[(1,Some(u64::MAX)),(1,Some(1))]);
    const PARENT_OVERFLOW: Option<u64> = cost::parent_from(Some(u64::MAX),Some(1),Some(0));
    assert_eq!(UNKNOWN,None);
    assert_eq!(NON_DOMINANT,None);
    assert_eq!(ZERO_UNKNOWN,None);
    assert_eq!(PRODUCT_OVERFLOW,None);
    assert_eq!(SUM_OVERFLOW,None);
    assert_eq!(PARENT_OVERFLOW,None);
    assert_eq!(SUM_OVERFLOW.ok_or(error(ErrorCode::RepresentationCapacityExceeded)),
        Err(error(ErrorCode::RepresentationCapacityExceeded)));
}

#[test]
fn real_single_owner_exact_budget_shortfall_early_cancel_and_empty_all_seal() {
    let keys = [23,23];
    let (business,snapshot) = tree_producer_round_trip::<Kind>(&keys,0,CancellationToken::empty()).unwrap();
    assert_eq!(business,Ok(()));
    assert_clean(snapshot,16,48,0,true);
    println!("07B真实冻结/释放成功={snapshot:?}");
    let (business,snapshot) = tree_producer_round_trip::<Kind>(&keys,1,CancellationToken::empty()).unwrap();
    assert_eq!(business,Err(error(ErrorCode::BudgetExceeded)));
    assert_clean(snapshot,16,48,1,false);
    println!("07B非空预算缺1未申请={snapshot:?}");
    let state = CancellationState::new();
    state.request_cancel();
    let (business,snapshot) = tree_producer_round_trip::<Kind>(&keys,0,state.token()).unwrap();
    assert_eq!(business,Err(error(ErrorCode::Cancelled)));
    assert_clean(snapshot,16,48,0,false);
    println!("07Bhelper入口取消未申请={snapshot:?}");
    let (business,snapshot) = tree_producer_round_trip::<Kind>(&[],0,CancellationToken::empty()).unwrap();
    assert_eq!(business,Ok(()));
    assert_clean(snapshot,0,0,0,true);
    println!("07B零源真实freeze/回收={snapshot:?}");
    assert_eq!(tree_producer_round_trip::<Kind>(&keys,49,CancellationToken::empty()).err(),Some(error(ErrorCode::BudgetExceeded)));
    assert_eq!(tree_producer_round_trip::<Kind>(&keys,u64::MAX,CancellationToken::empty()).err(),Some(error(ErrorCode::RepresentationCapacityExceeded)));
}

#[test]
fn real_resource_host_completes_all_514_words_before_freeze_and_release() {
    let keys = vec![7_u64;129];
    let (business,snapshot) = tree_producer_round_trip::<Kind>(&keys,0,CancellationToken::empty()).unwrap();
    assert_eq!(business,Ok(()));
    assert_clean(snapshot,1032,4112,0,true);
    println!("07B完整真实宿主 n129 N257/514字 build→freeze→归还后退账→seal={snapshot:?}");
}
