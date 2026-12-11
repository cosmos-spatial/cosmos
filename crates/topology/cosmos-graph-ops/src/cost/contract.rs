extern crate std;
use core::mem::size_of;
use cosmos_foundation::{CancellationToken, Error, Result};
use cosmos_graph_schema::{DirectedGraphSource, DirectedTopologyCsrLayout};
use cosmos_graph_checker::{CheckedDirectedTopology, PreparedDirectedTopology, directed_topology_checker_control_cost, directed_topology_result_control_cost};
use cosmos_graph_producer::directed_topology_producer_control_cost;
use cosmos_memory::{BufferLayout, Building, Frozen, LoanBuffer};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger, resource_entry_control_cost};
use super::{frames, arithmetic::sum, query};
type Src = DirectedGraphSource<'static>;
type L = DirectedTopologyCsrLayout;
type B = BudgetedBuffer<'static,u64,Building>;
type F = BudgetedBuffer<'static,u64,Frozen>;
type Ck = CheckedDirectedTopology<'static,'static,'static>;
type P = PreparedDirectedTopology<'static>;
type FR = core::result::Result<F,(Error,B)>;
type CR = core::result::Result<Ck,(Error,F)>;
type APR = core::result::Result<P,(Error,Ck)>;
fn s<T>() -> u128 { size_of::<T>() as u128 }

#[test]
fn independent_u128_worker_query_drop_and_real_child_chain() {
    let worker = s::<&Src>()+s::<L>()+s::<&ResourceLedger>()+s::<CancellationToken<'_>>()
        +s::<&L>()+s::<BufferLayout<u64>>()+s::<usize>()+s::<Result<B>>()+s::<B>()+s::<&mut B>()
        +s::<LoanBuffer<'_,u64>>()+s::<&mut LoanBuffer<'_,u64>>()+s::<Result<()>>()
        +s::<FR>()+2*s::<F>()+s::<(Error,B)>()+s::<Error>()+s::<B>()
        +s::<CR>()+2*s::<Ck>()+s::<(Error,F)>()+s::<Error>()+s::<F>()
        +s::<APR>()+s::<P>()+s::<(Error,Ck)>()+s::<Error>()+s::<Ck>()+s::<Result<P>>()+s::<Error>();
    let query_frame = 2*s::<Error>()+2*s::<Result<u64>>()+6*s::<u64>()+s::<Option<u64>>()+s::<bool>();
    let drop_building = s::<B>()+s::<()>();
    assert_eq!(frames::worker().unwrap() as u128,worker);
    assert_eq!(frames::query().unwrap() as u128,query_frame);
    assert_eq!(frames::drop_building().unwrap() as u128,drop_building);
    let parent = worker+query_frame+drop_building;
    assert_eq!(query::PARENT.unwrap() as u128,parent);
    let producer = directed_topology_producer_control_cost().unwrap() as u128;
    let checker = directed_topology_checker_control_cost().unwrap() as u128;
    let publish = directed_topology_result_control_cost().unwrap() as u128;
    let entry = resource_entry_control_cost::<u64>().unwrap() as u128;
    let quoted = query::directed_topology_operation_control_cost().unwrap();
    assert_eq!(quoted as u128,parent+producer.max(checker).max(publish).max(entry));
    std::println!("ops frames worker={worker} query={query_frame} dropB={drop_building} A_ops={parent} C06B={producer} C06C={checker} C_publish={publish} C03E64={entry} C_ops={quoted}");
}

#[test]
fn actual_ops_parent_rejects_unknown_and_overflow() {
    let original = frames::parent_terms();
    for slot in 0..original.len() {
        let mut changed = original; changed[slot].1 = None;
        assert_eq!(sum(&changed),None);
    }
    assert_eq!(sum(&[(0,None)]),None);
    assert_eq!(sum(&[(2,Some(u64::MAX))]),None);
    assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);
}
