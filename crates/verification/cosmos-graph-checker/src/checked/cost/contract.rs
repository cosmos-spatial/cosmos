extern crate std;
use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Error, Result};
use cosmos_graph_schema::{DirectedGraphSource, VertexKind, EdgeKind};
use cosmos_index::u64_schema_support_costs;
use cosmos_memory::{Frozen, SharedBuffer, shared_control_layout_control_cost};
use cosmos_runtime::{BudgetedBuffer, PreparedResult, shared_result_control_cost, shared_result_query_planning_control_cost};
use super::super::{CheckedDirectedTopology, PreparedDirectedTopology, DirectedTopologyResult};
use super::{arithmetic::{sum, maximum}, frames, support, query};
type Src = DirectedGraphSource<'static>;
type F = BudgetedBuffer<'static,u64,Frozen>;
type Ck = CheckedDirectedTopology<'static,'static,'static>;
type RP = PreparedResult<'static,u64>;
type P = PreparedDirectedTopology<'static>;
type G = DirectedTopologyResult;
type S = SharedBuffer<u64>;
type RPR = core::result::Result<RP,(Error,F)>;
type APR = core::result::Result<P,(Error,Ck)>;
type RFR = core::result::Result<S,(Error,RP)>;
type GFR = core::result::Result<G,(Error,P)>;
fn s<T>() -> u128 { size_of::<T>() as u128 }

#[test]
fn independent_u128_each_publish_frame_and_real_support_source() {
    // 逐槽独立书写，不调用生产 size/sum 或 parent_terms 形成参考值。
    let prepare = s::<Ck>()+s::<&Src>()+2*s::<*const Src>()+s::<bool>()+s::<Error>()+s::<(Error,Ck)>()
        +s::<&Src>()+s::<F>()+s::<RPR>()+s::<RP>()+s::<P>()+s::<(Error,F)>()+s::<Error>()+s::<F>()
        +s::<Ck>()+s::<(Error,Ck)>()+s::<APR>()+s::<Error>();
    let finish = s::<P>()+s::<CancellationToken<'_>>()+s::<Result<()>>()+s::<Error>()+s::<(Error,P)>()
        +s::<RP>()+s::<RFR>()+s::<S>()+s::<G>()+s::<(Error,RP)>()+s::<Error>()+s::<RP>()+s::<P>()
        +s::<(Error,P)>()+s::<GFR>()+s::<Error>();
    let packed = s::<&G>()+s::<&S>()+2*s::<&[u64]>();
    let observe = s::<CancellationToken<'_>>()+s::<bool>()+s::<Error>()+s::<Result<()>>();
    let query_frame = 2*s::<Error>()+2*s::<Result<u64>>()+4*s::<u64>()+s::<Option<u64>>()+s::<bool>();
    let dc = s::<Ck>()+s::<()>(); let dp = s::<P>()+s::<()>(); let dg = s::<G>()+s::<()>();
    for (actual,expected) in [(frames::prepare(),prepare),(frames::finish(),finish),(frames::packed(),packed),
        (frames::observe(),observe),(frames::query(),query_frame),(frames::drop_checked(),dc),
        (frames::drop_prepared(),dp),(frames::drop_result(),dg)] { assert_eq!(actual.unwrap() as u128,expected); }
    let parent = prepare+finish+packed+observe+query_frame+dc+dp+dg;
    assert_eq!(query::PARENT.unwrap() as u128,parent);
    const SCHEMA: Option<cosmos_index::U64SchemaSupportCosts> = u64_schema_support_costs::<VertexKind,EdgeKind>();
    let schema = SCHEMA.unwrap();
    let q03d = shared_result_query_planning_control_cost(Some(schema.two_buffer_cost_query)).unwrap() as u128;
    let lc = shared_control_layout_control_cost::<u64>().unwrap() as u128;
    let pointer = 2*s::<*const Src>()+s::<bool>();
    let k = q03d.max(lc).max(schema.scalar as u128).max(pointer);
    assert_eq!(support::SUPPORT.unwrap() as u128,k);
    let e03d = shared_result_control_cost::<u64>().unwrap() as u128;
    let quoted = query::directed_topology_result_control_cost().unwrap();
    assert_eq!(quoted as u128,parent+e03d.max(k));
    std::println!("publish frames prepare={prepare} finish={finish} packed={packed} observe={observe} query={query_frame} dropCk={dc} dropP={dp} dropG={dg}; A={parent} Q03B={} Q03D={q03d} LC={lc} scalar={} ptr={pointer} K={k} E03D={e03d} C_publish={quoted}",schema.two_buffer_cost_query,schema.scalar);
}

#[test]
fn actual_publish_aggregators_reject_unknown_non_dominant_and_overflow() {
    let original = frames::parent_terms();
    for slot in 0..original.len() {
        let mut changed = original; changed[slot].1 = None;
        assert_eq!(sum(&changed),None);
    }
    assert_eq!(sum(&[(0,None)]),None);
    assert_eq!(sum(&[(2,Some(u64::MAX))]),None);
    assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);
    assert_eq!(maximum(&[Some(u64::MAX),None]),None);
    assert_eq!(support::compute(None,Some(0),Some(0)),None);
    assert_eq!(support::compute(u64_schema_support_costs::<VertexKind,EdgeKind>(),None,Some(0)),None);
    assert_eq!(support::compute(u64_schema_support_costs::<VertexKind,EdgeKind>(),Some(0),None),None);
    assert_eq!(shared_result_query_planning_control_cost(None),None);
    assert_eq!(shared_result_query_planning_control_cost(Some(u64::MAX)),None);
}
