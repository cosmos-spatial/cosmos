//! 独立宽整数成本参考、五个真实范围及成功/错误/取消/预算边界封账。

use core::mem::size_of;
use cosmos_foundation::{CancellationState, CancellationToken, Error, ErrorCode, Result};
use cosmos_graph_schema::{DirectedGraphSource, VertexKind, VertexU64PropertyView, PartialVertexU64PropertyView,
    directed_topology_schema_control_cost, vertex_u64_property_control_cost};
use cosmos_index::{Domain, Position};
use cosmos_runtime::{LedgerSnapshot, LedgerState, ResourceLedger, resource_entry_control_cost};

mod vertex_property_support;
use vertex_property_support::{cost, host::round_trip};

type Src = DirectedGraphSource<'static>;
type Full = VertexU64PropertyView<'static, 'static, 'static>;
type Partial = PartialVertexU64PropertyView<'static, 'static, 'static, 'static>;
type D = Domain<VertexKind>;
type VP = Position<'static, VertexKind>;
fn s<T>() -> u128 { size_of::<T>() as u128 }
fn error(code: ErrorCode) -> Error { Error::new(code) }

/// 与生产const实现无调用依赖，按附件具名槽独立重建十四父和。
fn reference_property_parent() -> u128 {
    let construct_full = s::<&Src>()+s::<&[u64]>()+s::<CancellationToken<'_>>()+s::<Result<()>>()
        +s::<&D>()+s::<u64>()+s::<Result<usize>>()+2*s::<usize>()+s::<bool>()+s::<Full>()+s::<Error>()+s::<Result<Full>>();
    let construct_partial = s::<&Src>()+s::<&[u8]>()+s::<&[u64]>()+s::<CancellationToken<'_>>()
        +s::<Result<()>>()+s::<&D>()+s::<u64>()+s::<Result<usize>>()+4*s::<usize>()+2*s::<bool>()
        +s::<Result<bool>>()+s::<Partial>()+s::<Error>()+s::<Result<Partial>>();
    let step = s::<&[u8]>()+s::<&mut usize>()+s::<CancellationToken<'_>>()+s::<Result<()>>()
        +5*s::<usize>()+4*s::<bool>()+s::<Result<u8>>()+s::<u8>()+s::<Error>()+s::<Result<bool>>();
    let marker = s::<&[u8]>()+s::<usize>()+s::<Option<&u8>>()+s::<&u8>()+s::<u8>()+s::<Error>()+s::<Result<u8>>();
    let primitives = s::<&[u8]>()+s::<usize>() + s::<&[u8]>()+s::<usize>()+s::<Option<&u8>>();
    let identity = 2*s::<&Src>()+2*s::<&D>()+2*s::<*const D>()+s::<bool>()+s::<Error>()+s::<Result<()>>();
    let checks = s::<&Full>()+2*s::<&Src>()+s::<Result<()>>() + s::<&Partial>()+2*s::<&Src>()+s::<Result<()>>();
    let lengths = s::<&Full>()+s::<&Src>()+s::<&D>()+s::<u64>() + s::<&Partial>()+s::<&Src>()+s::<&D>()+s::<u64>();
    let read_full = s::<&Full>()+s::<VP>()+s::<&Src>()+s::<&D>()+2*s::<Result<u64>>()
        +s::<u64>()+s::<Result<usize>>()+s::<usize>()+s::<Error>();
    let read_partial = s::<&Partial>()+s::<VP>()+s::<&Src>()+s::<&D>()+2*s::<Result<u64>>()
        +2*s::<u64>()+s::<Result<usize>>()+s::<usize>()+s::<Result<u8>>()+s::<u8>()+s::<Option<u64>>()
        +s::<Error>()+s::<Result<Option<u64>>>();
    let query = 2*s::<Result<u64>>()+s::<Option<u64>>()+2*s::<u64>()+2*s::<Error>();
    construct_full+construct_partial+step+marker+primitives+identity+checks+lengths+read_full+read_partial+query
}

fn reference_host_frames() -> [u128;4] {
    let out_parameters = 2*s::<u64>()+4*s::<&[u64]>()+s::<&[u8]>()+s::<CancellationToken<'_>>();
    let out_plan = 7*s::<usize>()+7*s::<u64>()+6*s::<u64>()+7*s::<u64>()+s::<bool>()
        +s::<Option<u64>>()+s::<Result<u64>>()+s::<Error>();
    let out_book = s::<Result<ResourceLedger>>()+s::<ResourceLedger>();
    let out_exit = 2*s::<Result<()>>()+s::<LedgerSnapshot>()+s::<cost::Outcome>()+s::<Error>()+s::<Result<cost::Outcome>>();
    let run_parameters = s::<u64>()+4*s::<&[u64]>()+s::<&[u8]>()+s::<CancellationToken<'_>>();
    let run_source = s::<Result<Src>>()+s::<Src>()+s::<&Src>();
    let run_views = s::<Result<Full>>()+s::<Full>()+s::<Result<Partial>>()+s::<Partial>()+s::<&Full>()+s::<&Partial>();
    let run_exit = 2*s::<Result<()>>()+s::<Error>();
    let probe_parameters = s::<&Src>()+s::<&Full>()+s::<&Partial>();
    let probe_binding = s::<Result<()>>()+2*s::<u64>()+2*s::<bool>();
    let probe_read = s::<&D>()+s::<Result<VP>>()+s::<VP>()+s::<Result<u64>>()+s::<u64>()
        +s::<Result<Option<u64>>>()+s::<Option<u64>>();
    [out_parameters+out_plan+out_book+out_exit,run_parameters+run_source+run_views+run_exit,
        probe_parameters+probe_binding+probe_read+s::<Error>()+s::<Result<()>>(),s::<usize>()]
}

fn reference_control() -> u128 {
    let property = reference_property_parent()+u128::from(directed_topology_schema_control_cost().unwrap());
    reference_host_frames().into_iter().sum::<u128>()
        +property.max(u128::from(directed_topology_schema_control_cost().unwrap()))
            .max(u128::from(resource_entry_control_cost::<u64>().unwrap()))
}

/// 宿主前件由驱动核实；跨分配仅比较地址区间，不做无关指针相减。
fn assert_inputs_disjoint(sources: &[u64], targets: &[u64], full: &[u64], present: &[u8], partial: &[u64]) {
    let ranges = [(sources.as_ptr() as usize,sources.len()*size_of::<u64>()),
        (targets.as_ptr() as usize,targets.len()*size_of::<u64>()),
        (full.as_ptr() as usize,full.len()*size_of::<u64>()),(present.as_ptr() as usize,present.len()),
        (partial.as_ptr() as usize,partial.len()*size_of::<u64>())];
    for (i,(begin,len)) in ranges.iter().enumerate() {
        if *len == 0 { continue; }
        let end = begin.checked_add(*len).unwrap();
        for (other_begin,other_len) in &ranges[i+1..] {
            if *other_len == 0 { continue; }
            let other_end = other_begin.checked_add(*other_len).unwrap();
            assert!(end <= *other_begin || other_end <= *begin,"五实际借用范围必须不重叠");
        }
    }
}

fn assert_sealed(snapshot: LedgerSnapshot, lengths: [usize;5]) {
    let borrowed = (lengths[0] as u128+lengths[1] as u128+lengths[2] as u128+lengths[4] as u128)
        *s::<u64>()+lengths[3] as u128*s::<u8>();
    let control = reference_control();
    assert_eq!(snapshot.state,LedgerState::Sealed);
    assert_eq!(u128::from(snapshot.borrowed),borrowed);
    assert_eq!(u128::from(snapshot.exit),control);
    assert_eq!(u128::from(snapshot.used),control);
    assert_eq!(snapshot.pending,0);
    assert_eq!(u128::from(snapshot.limit),borrowed+control);
    assert_eq!(snapshot.reserved,snapshot.limit);
    assert_eq!(snapshot.high_water,snapshot.limit);
    assert!(snapshot.borrowed+snapshot.used+snapshot.pending<=snapshot.high_water);
    assert!(snapshot.high_water<=snapshot.reserved && snapshot.reserved<=snapshot.limit);
}

#[test]
fn independent_u128_four_host_frames_property_total_and_strict_planning() {
    let expected = reference_host_frames();
    for (index,(actual,expected)) in [cost::h_out(),cost::h_run(),cost::h_probe(),cost::h_size8()].into_iter().zip(expected).enumerate() {
        assert_eq!(u128::from(actual.unwrap()),expected,"宿主H[{index}]");
    }
    let outer: u128 = expected.into_iter().sum();
    assert_eq!(u128::from(cost::outer().unwrap()),outer);
    let property = reference_property_parent()+u128::from(directed_topology_schema_control_cost().unwrap());
    assert_eq!(u128::from(vertex_u64_property_control_cost().unwrap()),property);
    assert_eq!(reference_control(),outer+property.max(u128::from(resource_entry_control_cost::<u64>().unwrap())));
    assert_eq!(cost::sum(&[(0,None)]),None);
    assert_eq!(cost::sum(&[(2,Some(u64::MAX))]),None);
    assert_eq!(cost::sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);
    assert_eq!(cost::maximum(&[Some(999),None,Some(1)]),None);
    println!("09A宿主H={expected:?}; Ahost={outer}; C_property={property}; E={}",reference_control());
}

#[test]
fn real_five_ranges_success_source_full_partial_errors_and_cancel_all_seal() {
    let sources = [0,2];
    let targets = [1,2];
    let full = [0,u64::MAX,7];
    let present = [1_u8,0,1];
    let partial = [u64::MAX,0,9];
    assert_inputs_disjoint(&sources,&targets,&full,&present,&partial);
    let (result,snapshot) = round_trip(3,&sources,&targets,&full,&present,&partial,0,CancellationToken::empty()).unwrap();
    assert_eq!(result,Ok(())); assert_sealed(snapshot,[2,2,3,3,3]);
    println!("09A五范围成功={snapshot:?}");
    let (result,snapshot) = round_trip(3,&sources,&targets[..1],&full,&present,&partial,0,CancellationToken::empty()).unwrap();
    assert_eq!(result,Err(error(ErrorCode::CandidateRejected))); assert_sealed(snapshot,[2,1,3,3,3]);
    let bad_sources = [3_u64,0];
    assert_inputs_disjoint(&bad_sources,&targets,&full,&present,&partial);
    let (result,snapshot) = round_trip(3,&bad_sources,&targets,&full,&present,&partial,0,CancellationToken::empty()).unwrap();
    assert_eq!(result,Err(error(ErrorCode::CandidateRejected))); assert_sealed(snapshot,[2,2,3,3,3]);
    let (result,snapshot) = round_trip(3,&sources,&targets,&full[..2],&present,&partial,0,CancellationToken::empty()).unwrap();
    assert_eq!(result,Err(error(ErrorCode::CandidateRejected))); assert_sealed(snapshot,[2,2,2,3,3]);
    let bad_markers = [0_u8,2,1];
    assert_inputs_disjoint(&sources,&targets,&full,&bad_markers,&partial);
    let (result,snapshot) = round_trip(3,&sources,&targets,&full,&bad_markers,&partial,0,CancellationToken::empty()).unwrap();
    assert_eq!(result,Err(error(ErrorCode::CandidateRejected))); assert_sealed(snapshot,[2,2,3,3,3]);
    let state = CancellationState::new(); state.request_cancel();
    let (result,snapshot) = round_trip(3,&sources,&targets,&full,&present,&partial,0,state.token()).unwrap();
    assert_eq!(result,Err(error(ErrorCode::Cancelled))); assert_sealed(snapshot,[2,2,3,3,3]);
    let (result,snapshot) = round_trip(0,&[],&[],&[],&[],&[],0,CancellationToken::empty()).unwrap();
    assert_eq!(result,Ok(())); assert_sealed(snapshot,[0;5]);
}

#[test]
fn reserve_shortfall_precedes_business_cancel_and_full_257_entry_is_borrowed() {
    let sources = [0_u64]; let targets = [256_u64];
    let full = [u64::MAX;257]; let present = [1_u8;257]; let partial = [0_u64;257];
    assert_inputs_disjoint(&sources,&targets,&full,&present,&partial);
    let (result,snapshot) = round_trip(257,&sources,&targets,&full,&present,&partial,0,CancellationToken::empty()).unwrap();
    assert_eq!(result,Ok(())); assert_sealed(snapshot,[1,1,257,257,257]);
    println!("09A跨256完整借用成功={snapshot:?}");
    let state = CancellationState::new(); state.request_cancel();
    assert_eq!(round_trip(257,&sources,&targets,&full,&present,&partial,1,state.token()).err(),Some(error(ErrorCode::BudgetExceeded)),
        "私有验证外层先预算，未进入Source取消");
    assert_eq!(round_trip(257,&sources,&targets,&full,&present,&partial,u64::MAX,CancellationToken::empty()).err(),Some(error(ErrorCode::RepresentationCapacityExceeded)));
}
