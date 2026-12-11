//! 独立 u128 参考按参数、局部、完整返回及传播 Error 重建，不调用生产公式求期望。

extern crate std;

use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_graph_schema::{DirectedGraphSource, TopologyCsrCandidateView, VertexKind, EdgeKind, directed_topology_schema_control_cost};
use cosmos_index::{Domain, Position, u64_schema_support_costs};
use cosmos_memory::{Frozen, OwnedBuffer, shared_query_control_cost, shared_query_planning_control_cost};
use cosmos_runtime::{BudgetedBuffer, two_buffer_control_cost};
use crate::CheckedDirectedTopology;
use super::{frames, support, query, arithmetic::{sum, maximum}};

type Src = DirectedGraphSource<'static>;
type View = TopologyCsrCandidateView<'static,'static,'static>;
type F = BudgetedBuffer<'static,u64,Frozen>;
type Ck = CheckedDirectedTopology<'static,'static,'static>;
type CR = core::result::Result<Ck,(Error,F)>;
type V = Domain<VertexKind>;
type E = Domain<EdgeKind>;
type EP = Position<'static,EdgeKind>;
type VP = Position<'static,VertexKind>;

fn s<T>() -> u128 { size_of::<T>() as u128 }
fn frame(parameters: &[u128], locals: &[u128], returned: u128, fallible: bool) -> u128 {
    parameters.iter().chain(locals).copied().sum::<u128>() + returned + if fallible { s::<Error>() } else { 0 }
}

#[test]
fn independent_u128_every_frame_parent_support_and_runtime_query() {
    let check = frame(&[s::<&Src>(),s::<F>(),s::<CancellationToken<'_>>()],
        &[s::<&F>(),s::<Result<()>>(),s::<Error>(),s::<(Error,F)>(),s::<CR>()],s::<CR>(),true);
    let handoff = frame(&[s::<&Src>(),s::<F>(),s::<CancellationToken<'_>>()],
        &[s::<Result<()>>(),s::<Error>(),s::<(Error,F)>(),s::<Ck>()],s::<CR>(),true);
    let verify = frame(&[s::<&Src>(),s::<&F>(),s::<CancellationToken<'_>>()],
        &[s::<Result<()>>(),s::<&[u64]>(),s::<Result<View>>(),s::<View>(),s::<&V>(),s::<&E>(),2*s::<u64>(),s::<&View>()],s::<Result<()>>(),true);
    let offsets_loop = frame(&[s::<&View>(),2*s::<u64>(),s::<CancellationToken<'_>>()],
        &[2*s::<u64>(),2*s::<&mut u64>(),s::<Result<bool>>(),s::<bool>()],s::<Result<()>>(),true);
    let offsets_step = frame(&[s::<&View>(),2*s::<u64>(),2*s::<&mut u64>(),s::<CancellationToken<'_>>()],
        &[s::<Result<()>>(),7*s::<u64>(),6*s::<bool>(),s::<Result<u64>>()],s::<Result<bool>>(),true);
    let rows_loop = frame(&[s::<&Src>(),s::<&View>(),2*s::<u64>(),s::<CancellationToken<'_>>()],
        &[4*s::<u64>(),s::<bool>(),4*s::<&mut u64>(),s::<&mut bool>(),s::<Result<bool>>(),s::<bool>()],s::<Result<()>>(),true);
    let rows_step = frame(&[s::<&Src>(),s::<&View>(),2*s::<u64>(),4*s::<&mut u64>(),s::<&mut bool>(),s::<CancellationToken<'_>>()],
        &[s::<Result<()>>(),12*s::<u64>(),s::<usize>(),5*s::<bool>(),s::<&E>(),s::<Result<u64>>(),s::<Result<EP>>(),s::<EP>(),s::<Result<VP>>(),2*s::<VP>()],s::<Result<bool>>(),true);
    let packed_for = frame(&[s::<&Ck>(),s::<&Src>()],
        &[2*s::<*const Src>(),s::<bool>(),s::<&F>(),s::<&[u64]>()],s::<Result<&[u64]>>(),true);
    let observe = frame(&[s::<CancellationToken<'_>>()],&[s::<bool>()],s::<Result<()>>(),true);
    let query_frame = frame(&[],&[s::<Error>(),s::<Result<u64>>(),5*s::<u64>(),s::<Option<u64>>(),s::<Result<u64>>()],s::<Result<u64>>(),true);
    let combine = frame(&[5*s::<u64>()],&[s::<Error>(),s::<u64>(),s::<bool>(),s::<Option<u64>>(),s::<Result<u64>>()],s::<Result<u64>>(),true);
    let frozen_slice = frame(&[s::<&F>()],&[s::<&OwnedBuffer<u64,Frozen>>(),s::<&[u64]>()],s::<&[u64]>(),false);
    let drop_checked = frame(&[s::<Ck>()],&[],s::<()>(),false);
    let drop_frozen = frame(&[s::<F>()],&[],s::<()>(),false);
    let pointer = frame(&[2*s::<*const Src>()],&[],s::<bool>(),false);
    let parents = [
        ("check",frames::check(),check),("handoff",frames::handoff(),handoff),("verify",frames::verify(),verify),
        ("offsets_loop",frames::offsets_loop(),offsets_loop),("offsets_step",frames::offsets_step(),offsets_step),
        ("rows_loop",frames::rows_loop(),rows_loop),("rows_step",frames::rows_step(),rows_step),
        ("packed_for",frames::packed_for(),packed_for),("observe",frames::observe(),observe),
        ("query",frames::query(),query_frame),("combine",frames::combine(),combine),
        ("frozen_slice",frames::frozen_slice(),frozen_slice),("drop_checked",frames::drop_checked(),drop_checked),
        ("drop_frozen",frames::drop_frozen(),drop_frozen),
    ];
    let parent = parents.iter().map(|entry| entry.2).sum::<u128>();
    for (name, actual, expected) in parents {
        assert_eq!(actual.map(u128::from),Some(expected),"完整帧{name}");
        std::println!("H_{name}={expected}");
    }
    assert_eq!(frames::ptr_eq().map(u128::from),Some(pointer));
    assert_eq!(query::LOCAL_PARENT.map(u128::from),Some(parent));
    let low = u64_schema_support_costs::<VertexKind,EdgeKind>().unwrap();
    let qp = u128::from(shared_query_planning_control_cost().unwrap());
    let k = [u128::from(low.scalar),u128::from(low.domain),u128::from(low.two_buffer_cost_query),qp,pointer].into_iter().max().unwrap();
    assert_eq!(query::SUPPORT.map(u128::from),Some(k));
    let g = u128::from(directed_topology_schema_control_cost().unwrap());
    let m = u128::from(shared_query_control_cost::<u64>().unwrap());
    let e64 = u128::from(two_buffer_control_cost::<u64>().unwrap());
    let expected = parent + [g,m,e64,k].into_iter().max().unwrap();
    assert_eq!(u128::from(crate::directed_topology_checker_control_cost().unwrap()),expected);
    std::println!("C06C={expected}; A={parent}; G={g}; M={m}; E64={e64}; K={k}; QP={qp}; Kptr={pointer}");
}

#[test]
fn real_const_aggregates_reject_unknown_overflow_and_runtime_combine_boundary() {
    let complete = frames::parent_terms();
    for index in 0..complete.len() {
        let mut unknown = complete;
        unknown[index].1 = None;
        assert_eq!(sum(&unknown),None,"真实父帧未知不可忽略");
    }
    let mut bad = complete;
    bad[0].1 = Some(u64::MAX);
    assert_eq!(sum(&bad),None);
    bad = complete;
    bad[0].0 = u64::MAX;
    assert_eq!(sum(&bad),None);
    assert_eq!(support::compute(None,Some(1),Some(1)),None);
    assert_eq!(support::compute(u64_schema_support_costs::<VertexKind,EdgeKind>(),None,Some(1)),None);
    assert_eq!(support::compute(u64_schema_support_costs::<VertexKind,EdgeKind>(),Some(1),None),None);
    assert_eq!(maximum(&[Some(999),None,Some(1)]),None);
    assert_eq!(sum(&[(0,None)]),None);
    assert_eq!(sum(&[(2,Some(u64::MAX))]),None);
    assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);
    assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(0))]),Some(u64::MAX));
    let error = Error::new(ErrorCode::RepresentationCapacityExceeded);
    assert_eq!(query::combine_control_cost(u64::MAX,1,0,0,0),Err(error));
    assert_eq!(query::combine_control_cost(u64::MAX-7,1,7,3,2),Ok(u64::MAX));
    assert_eq!(query::combine_control_cost(120,4,5,1000,3),Ok(1120));
}
