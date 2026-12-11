//! 独立完整宿主u128参考及真实两范围、单owner、失败回收与跨步集成。

use core::mem::size_of;
use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode, Result};
use cosmos_graph_schema::{SourceTreeCandidateView, source_tree_schema_control_cost};
use cosmos_index::{U64KeySource, u64_schema_support_costs};
use cosmos_memory::{BufferLayout, Building, LoanBuffer};
use cosmos_runtime::{BudgetedBuffer, LedgerSnapshot, LedgerState, ResourceLedger,
    resource_entry_control_cost, two_buffer_control_cost};

mod tree_support;
use tree_support::{cost, shared_cost, host::round_trip};

enum Kind {}
fn s<T>() -> u128 { size_of::<T>() as u128 }
fn error(code: ErrorCode) -> Error { Error::new(code) }
fn control() -> u64 {
    let children = [two_buffer_control_cost::<u64>().unwrap(),resource_entry_control_cost::<u64>().unwrap(),
        source_tree_schema_control_cost::<Kind>().unwrap(),cost::primitive::<Kind>().unwrap(),cost::query::<Kind>().unwrap()];
    cost::outer::<Kind>().unwrap()+children.into_iter().max().unwrap()
}
fn assert_clean(snapshot: LedgerSnapshot, borrowed: u64, payload: u64, shortfall: u64, acquired: bool) {
    let initial = borrowed+control();
    assert_eq!(snapshot.state,LedgerState::Sealed);
    assert_eq!(snapshot.borrowed,borrowed);
    assert_eq!(snapshot.exit,control());
    assert_eq!(snapshot.used,control());
    assert_eq!(snapshot.pending,0);
    assert_eq!(snapshot.limit,initial+payload);
    assert_eq!(snapshot.reserved,snapshot.limit-shortfall);
    assert_eq!(snapshot.high_water,initial+if acquired { payload } else { 0 });
    assert!(snapshot.borrowed+snapshot.used+snapshot.pending<=snapshot.high_water);
    assert!(snapshot.high_water<=snapshot.reserved && snapshot.reserved<=snapshot.limit);
}

#[test]
fn independent_u128_all_host_slots_and_actual_const_failures() {
    type Src = U64KeySource<'static,Kind>;
    type View = SourceTreeCandidateView<'static,'static,'static,Kind>;
    type X = BufferLayout<u64>;
    type Owner = BudgetedBuffer<'static,u64,Building>;
    let out_parameters = 2*s::<&[u64]>()+s::<u64>()+s::<CancellationToken<'_>>();
    let out_numeric = 3*s::<usize>()+5*s::<u64>()+11*s::<u64>()+s::<bool>()
        +s::<Option<u64>>()+s::<Result<u64>>();
    let out_planning = s::<Error>()+s::<Result<X>>()+s::<X>()+s::<Result<ResourceLedger>>()+s::<ResourceLedger>();
    let out_exit = 2*s::<Result<()>>()+s::<LedgerSnapshot>()+s::<cost::Outcome>()+s::<Error>()+s::<Result<cost::Outcome>>();
    let out = out_parameters+out_numeric+out_planning+out_exit;
    let run_parameters = 2*s::<&[u64]>()+s::<X>()+s::<&ResourceLedger>()+s::<CancellationToken<'_>>();
    let run_setup = s::<bool>()+s::<Result<Src>>()+s::<Src>()+s::<Result<Owner>>()+s::<Owner>()+s::<LoanBuffer<'_,u64>>();
    let run_decode = s::<Result<()>>()+s::<&[u64]>()+s::<Result<View>>()+s::<View>()+s::<Result<()>>();
    let run = run_parameters+run_setup+run_decode+s::<Error>()+s::<Result<()>>();
    let probe_parameters = s::<&Src>()+s::<&View>();
    let probe_steps = s::<Result<()>>()+s::<usize>()+s::<bool>()+s::<Result<u64>>()+s::<u64>()+s::<u64>();
    let probe = probe_parameters+probe_steps+s::<Error>()+s::<Result<()>>();
    let copy_parameters = s::<&[u64]>()+s::<&mut LoanBuffer<'_,u64>>()+s::<CancellationToken<'_>>();
    let copy_loop = copy_parameters+s::<Result<bool>>()+s::<bool>()+s::<Error>()+s::<Result<()>>();
    let copy_step = copy_parameters+5*s::<usize>()+5*s::<bool>()+s::<Option<&u64>>()+s::<u64>()
        +s::<Result<()>>()+s::<Error>()+s::<Result<bool>>();
    for (name,actual,expected) in [("out",cost::h_out(),out),("run",cost::h_run::<Kind>(),run),
        ("probe",cost::h_probe::<Kind>(),probe),("copy_loop",shared_cost::h_copy_loop(),copy_loop),
        ("copy_step",shared_cost::h_copy_step(),copy_step)] {
        assert_eq!(u128::from(actual.unwrap()),expected,"完整宿主帧{name}");
    }
    let outer = out+run+(copy_loop+copy_step).max(probe);
    assert_eq!(u128::from(cost::outer::<Kind>().unwrap()),outer);
    let support = u64_schema_support_costs::<Kind,Kind>().unwrap();
    let k = u128::from(support.scalar).max(u128::from(support.layout)).max(u128::from(support.loan));
    let q = u128::from(support.two_buffer_cost_query);
    assert_eq!(u128::from(cost::primitive::<Kind>().unwrap()),k);
    assert_eq!(u128::from(cost::query::<Kind>().unwrap()),q);
    let child = u128::from(two_buffer_control_cost::<u64>().unwrap())
        .max(u128::from(resource_entry_control_cost::<u64>().unwrap()))
        .max(u128::from(source_tree_schema_control_cost::<Kind>().unwrap())).max(k).max(q);
    assert_eq!(u128::from(control()),outer+child);
    assert_eq!(shared_cost::sum(&[(0,None)]),None);
    assert_eq!(shared_cost::sum(&[(2,Some(u64::MAX))]),None);
    assert_eq!(shared_cost::sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);
    assert_eq!(shared_cost::maximum(&[Some(999),None,Some(1)]),None,"非主导未知不可忽略");
    assert_eq!(shared_cost::outer_from(Some(1),Some(1),Some(100),Some(100),None),None);
    println!("07A宿主 H_out={out} H_run={run} H_probe={probe} H_copy_loop={copy_loop} H_copy_step={copy_step}; Ahost={outer} Khost={k} Q03B={q} child={child} E={}",control());
}

#[test]
fn real_single_owner_success_bad_shape_shortfall_and_early_cancel_all_seal() {
    let keys = [23,23];
    let fixture = [1,0,1,2,0,0];
    let (result,snapshot) = round_trip::<Kind>(&keys,&fixture,0,CancellationToken::empty()).unwrap();
    assert_eq!(result,Ok(()));
    assert_clean(snapshot,64,48,0,true);
    println!("07A真实成功快照={snapshot:?}");
    let (result,snapshot) = round_trip::<Kind>(&keys,&fixture[..5],0,CancellationToken::empty()).unwrap();
    assert_eq!(result,Err(error(ErrorCode::CandidateRejected)));
    assert_clean(snapshot,56,40,0,true);
    let (result,snapshot) = round_trip::<Kind>(&keys,&fixture,1,CancellationToken::empty()).unwrap();
    assert_eq!(result,Err(error(ErrorCode::BudgetExceeded)));
    assert_clean(snapshot,64,48,1,false);
    println!("07A预算缺1快照={snapshot:?}");
    let state = CancellationState::new();
    state.request_cancel();
    let (result,snapshot) = round_trip::<Kind>(&keys,&fixture,0,state.token()).unwrap();
    assert_eq!(result,Err(error(ErrorCode::Cancelled)));
    assert_clean(snapshot,64,48,0,false);
    let (result,snapshot) = round_trip::<Kind>(&[],&[],0,CancellationToken::empty()).unwrap();
    assert_eq!(result,Ok(()));
    assert_clean(snapshot,0,0,0,true);
    assert_eq!(round_trip::<Kind>(&keys,&fixture,49,CancellationToken::empty()).err(),Some(error(ErrorCode::BudgetExceeded)));
    assert_eq!(round_trip::<Kind>(&keys,&fixture,u64::MAX,CancellationToken::empty()).err(),Some(error(ErrorCode::RepresentationCapacityExceeded)));
}

#[test]
fn full_entry_copies_more_than_256_words_then_decodes_and_releases() {
    let keys = vec![7_u64;129];
    let fixture: Vec<u64> = (0..514).collect();
    let (result,snapshot) = round_trip::<Kind>(&keys,&fixture,0,CancellationToken::empty()).unwrap();
    assert_eq!(result,Ok(()),"完整入口必须完成多次copy步进后解码");
    assert_clean(snapshot,5144,4112,0,true);
    println!("07A跨256完整入口 n=129 N=257 words=514 B=5144 D=4112 快照={snapshot:?}");
}
