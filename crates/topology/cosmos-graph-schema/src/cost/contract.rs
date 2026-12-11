//! 独立 u128 逐槽和调用图参考；不调用生产帧函数生成期望值。

extern crate std;

use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Error, Result};
use cosmos_index::{Domain, Position, u64_schema_support_costs};
use cosmos_memory::BufferLayout;
use crate::{DirectedGraphSource, DirectedTopologyCsrLayout, TopologyCsrCandidateView, VertexKind, EdgeKind, directed_topology_schema_control_cost};
use super::{frames, chains, arithmetic::{sum, maximum}};

type Source = DirectedGraphSource<'static>;
type Layout = DirectedTopologyCsrLayout;
type View = TopologyCsrCandidateView<'static, 'static, 'static>;
type V = Domain<VertexKind>;
type E = Domain<EdgeKind>;
type VP = Position<'static, VertexKind>;
type EP = Position<'static, EdgeKind>;
type Allocation = BufferLayout<u64>;
type M = &'static mut [u64];
type P2 = (M,M);
type P5 = (M,M,M,M,M);
fn s<T>() -> u128 { size_of::<T>() as u128 }
fn peak(values: &[u128]) -> u128 { values.iter().copied().max().unwrap() }

#[test]
fn independent_u128_every_complete_frame_and_serial_chain() {
    let support = u64_schema_support_costs::<VertexKind, EdgeKind>().unwrap();
    let scalar = u128::from(support.scalar);
    let domain = u128::from(support.domain);
    let layout_support = u128::from(support.layout);
    let observed = s::<CancellationToken<'_>>() + s::<bool>() + s::<Error>() + s::<Result<()>>();
    let read = s::<&[u64]>() + s::<usize>() + s::<Option<&u64>>() + s::<u64>() + s::<Error>() + s::<Result<u64>>();
    let to64 = s::<usize>() + s::<Option<u64>>() + s::<u64>() + s::<Error>() + s::<Result<u64>>();
    let tousize = s::<u64>() + s::<Option<usize>>() + s::<usize>() + s::<Error>() + s::<Result<usize>>();
    let add = 2*s::<u64>() + s::<Option<u64>>() + s::<u64>() + s::<Error>() + s::<Result<u64>>();
    let get_v = s::<&Source>() + s::<&V>();
    let get_e = s::<&Source>() + s::<&E>();
    let new_parameters = s::<u64>() + 2*s::<&[u64]>() + s::<CancellationToken<'_>>();
    let new_scan = s::<Result<()>>() + 2*s::<usize>() + s::<bool>() + s::<Result<u64>>() + s::<u64>()
        + s::<usize>() + s::<Result<bool>>() + s::<bool>();
    let new_objects = s::<V>() + s::<E>() + s::<Source>() + s::<Error>() + s::<Result<Source>>();
    let new_source = new_parameters + new_scan + new_objects;
    let step_parameters = s::<u64>() + 2*s::<&[u64]>() + s::<&mut usize>() + s::<CancellationToken<'_>>();
    let step_state = s::<Result<()>>() + 5*s::<usize>() + 4*s::<bool>() + s::<Result<u64>>() + 2*s::<u64>();
    let step = step_parameters + step_state + s::<Error>() + s::<Result<bool>>();
    let endpoint_parameters = s::<&Source>() + s::<EP>();
    let endpoint_reads = s::<Result<u64>>() + 2*s::<u64>() + s::<Result<usize>>() + s::<usize>();
    let endpoint = endpoint_parameters + endpoint_reads + s::<Error>() + s::<Result<VP>>();
    let layout_parameters = 2*s::<u64>();
    let layout_numeric = s::<Result<u64>>() + 5*s::<u64>() + s::<Result<usize>>() + 3*s::<usize>();
    let layout_objects = s::<Result<Allocation>>() + s::<Allocation>() + s::<Layout>() + s::<Error>() + s::<Result<Layout>>();
    let new_layout = layout_parameters + layout_numeric + layout_objects;
    let count = s::<&Layout>() + s::<usize>();
    let allocation = s::<&Layout>() + s::<Allocation>();
    let checked_split = s::<M>() + s::<usize>() + s::<Option<P2>>();
    let split_parameters = s::<&Layout>() + s::<M>();
    let split_shape = 2*s::<usize>() + s::<bool>();
    let split_parts = 4*s::<Option<P2>>() + 4*s::<P2>() + 8*s::<M>() + s::<P5>();
    let split = split_parameters + split_shape + split_parts + s::<Error>() + s::<Result<P5>>();
    let view_parameters = s::<&Source>() + s::<&[u64]>() + s::<CancellationToken<'_>>();
    let view_shape = s::<Result<()>>() + s::<&V>() + s::<&E>() + 2*s::<u64>() + s::<Result<Layout>>()
        + s::<Layout>() + 2*s::<usize>() + s::<bool>() + s::<Result<u64>>() + 2*s::<u64>();
    let new_view = view_parameters + view_shape + s::<View>() + s::<Error>() + s::<Result<View>>();
    let ptr_eq = 2*s::<*const Source>() + s::<bool>();
    let check = s::<&View>() + s::<&Source>() + 2*s::<*const Source>() + s::<bool>() + s::<Error>() + s::<Result<()>>();
    let column_parameters = s::<&View>() + s::<EP>() + s::<usize>();
    let column_locals = s::<&E>() + s::<Result<u64>>() + s::<u64>() + s::<Result<usize>>() + 2*s::<usize>();
    let column = column_parameters + column_locals + s::<Error>() + s::<Result<u64>>();
    // 两个端点包装直接尾返回，不额外形成 ? 传播 Error 槽。
    let wrapper = s::<&View>() + s::<EP>() + s::<usize>() + s::<Result<u64>>();
    let offset = s::<&View>() + s::<u64>() + s::<&V>() + s::<u64>() + s::<bool>()
        + s::<Result<usize>>() + 2*s::<usize>() + s::<Error>() + s::<Result<u64>>();
    let out = s::<&View>() + s::<u64>() + s::<&E>() + s::<u64>() + s::<bool>()
        + s::<Result<usize>>() + 2*s::<usize>() + s::<Error>() + s::<Result<u64>>();
    let query = s::<Option<u64>>() + s::<u64>() + s::<Error>() + s::<Result<u64>>();
    for (name, actual, expected) in [
        ("observe",frames::observe(),observed),("read64",frames::read64(),read),
        ("to_u64",frames::to_u64(),to64),("to_usize",frames::to_usize(),tousize),("add64",frames::add64(),add),
        ("vertex_domain",frames::vertex_domain(),get_v),("edge_domain",frames::edge_domain(),get_e),
        ("Source.new",frames::source_new(),new_source),("source_step",frames::source_step(),step),
        ("Source.endpoint",frames::source_endpoint(),endpoint),("Layout.new",frames::layout_new(),new_layout),
        ("Layout.count",frames::layout_count(),count),("Layout.allocation",frames::layout_allocation(),allocation),
        ("std.checked_split",frames::checked_split(),checked_split),("Layout.split",frames::layout_split(),split),
        ("View.new",frames::view_new(),new_view),("ptr.eq",frames::source_ptr_eq(),ptr_eq),
        ("check_source",frames::check_source(),check),("read_column",frames::read_edge(),column),
        ("endpoint_wrapper",frames::edge_value(),wrapper),("offset",frames::offset_value(),offset),
        ("out_edge",frames::out_edge_value(),out),("query",frames::query(),query),
    ] { assert_eq!(u128::from(actual.unwrap()), expected, "完整 H: {name}"); }
    let observe_chain = observed + scalar;
    let read_chain = read + scalar;
    let to64_chain = to64 + scalar;
    let tousize_chain = tousize + scalar;
    let add_chain = add + scalar;
    let step_chain = step + peak(&[observe_chain,read_chain]);
    let source_chain = new_source + peak(&[observe_chain,to64_chain,step_chain,domain,scalar]);
    let endpoint_chain = endpoint + peak(&[domain,tousize_chain,read_chain]);
    let layout_chain = new_layout + peak(&[add_chain,tousize_chain,layout_support]);
    let count_chain = count + layout_support;
    let split_chain = split + peak(&[count_chain,checked_split,scalar]);
    let view_chain = new_view + peak(&[observe_chain,get_v,get_e,domain,layout_chain,count_chain,read_chain,scalar]);
    let check_chain = check + peak(&[ptr_eq,scalar]);
    let column_chain = column + peak(&[get_e,domain,tousize_chain,read_chain]);
    let wrapper_chain = wrapper + column_chain;
    let offset_chain = offset + peak(&[get_v,domain,tousize_chain,read_chain,scalar]);
    let out_chain = out + peak(&[get_e,domain,tousize_chain,read_chain,scalar]);
    let query_chain = query + scalar;
    let c = chains::compute(&support);
    for (name, actual, expected) in [
        ("observe",c.observe,observe_chain),("read64",c.read64,read_chain),("to64",c.to_u64,to64_chain),
        ("tousize",c.to_usize,tousize_chain),("add64",c.add64,add_chain),
        ("getV",c.vertex_domain,get_v),("getE",c.edge_domain,get_e),("step",c.source_step,step_chain),
        ("Source.new",c.source_new,source_chain),("Source.endpoint",c.source_endpoint,endpoint_chain),
        ("Layout.new",c.layout_new,layout_chain),("Layout.count",c.layout_count,count_chain),
        ("Layout.allocation",c.layout_allocation,allocation),("View.new",c.view_new,view_chain),
        ("Layout.split",c.layout_split,split_chain),
        ("check",c.check_source,check_chain),("column",c.read_edge,column_chain),
        ("source_value",c.source_value,wrapper_chain),("target_value",c.target_value,wrapper_chain),
        ("offset",c.offset_value,offset_chain),("out",c.out_edge_value,out_chain),("query",c.query,query_chain),
    ] { assert_eq!(u128::from(actual.unwrap()), expected, "完整链: {name}"); }
    let expected = peak(&[observe_chain,read_chain,to64_chain,tousize_chain,add_chain,get_v,get_e,step_chain,
        source_chain,endpoint_chain,layout_chain,count_chain,allocation,split_chain,view_chain,check_chain,column_chain,
        wrapper_chain,offset_chain,out_chain,query_chain]);
    assert_eq!(u128::from(directed_topology_schema_control_cost().unwrap()), expected);
    std::println!("schema含06B切分={expected}; H_source={new_source}; H_step={step}; H_layout={new_layout}; H_view={new_view}; H_split={split}; split链={split_chain}; Source链={source_chain}; Layout链={layout_chain}; View链={view_chain}");
}

#[test]
fn non_dominant_unknown_and_checked_add_mul_fail_whole_real_aggregate() {
    let support = u64_schema_support_costs::<VertexKind, EdgeKind>().unwrap();
    let complete = chains::compute(&support);
    assert!(complete.vertex_domain.unwrap() < complete.view_new.unwrap());
    let mut unknown = complete;
    unknown.vertex_domain = None;
    assert_eq!(chains::aggregate(unknown), None, "非主导链未知也必须拒绝整体");
    assert_eq!(chains::quote(None), None);
    let mut overflow = complete;
    overflow.observe = sum(&[(1,Some(u64::MAX)),(1,Some(1))]);
    assert_eq!(chains::aggregate(overflow), None, "实际聚合拒绝加法溢出子链");
    overflow = complete;
    overflow.layout_allocation = sum(&[(2,Some(u64::MAX))]);
    assert_eq!(chains::aggregate(overflow), None, "实际聚合拒绝乘法溢出子链");
    assert_eq!(sum(&[(0,None)]), None, "先传播未知，再乘零");
    assert_eq!(maximum(&[Some(96),None,Some(64)]), None);
    assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(0))]), Some(u64::MAX));
}
