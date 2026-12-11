//! 独立 u128 参考：参数、局部、完整返回和传播 Error 分别构造。

extern crate std;

use core::mem::size_of;
use cosmos_foundation::{CancellationToken,Error,Result};
use cosmos_graph_schema::{DirectedGraphSource,DirectedTopologyCsrLayout,VertexKind,EdgeKind,directed_topology_schema_control_cost};
use cosmos_index::{Domain,Position,u64_schema_support_costs,u64_loan_write_support_costs};
use cosmos_memory::LoanBuffer;
use super::{frames,paths,support,query,arithmetic::{sum,maximum}};

type Source=DirectedGraphSource<'static>;
type Layout=DirectedTopologyCsrLayout;
type M=&'static mut [u64];
type P5=(M,M,M,M,M);
type V=Domain<VertexKind>;
type E=Domain<EdgeKind>;
type VP=Position<'static,VertexKind>;
type EP=Position<'static,EdgeKind>;
fn s<T>() -> u128 { size_of::<T>() as u128 }
fn peak(values: &[u128]) -> u128 { values.iter().copied().max().unwrap() }
fn frame(parameters: &[u128],locals: &[u128],returned: u128,fallible: bool) -> u128 {
    parameters.iter().chain(locals).copied().sum::<u128>()+returned+if fallible { s::<Error>() } else { 0 }
}

#[test]
fn independent_u128_every_complete_frame_parent_path_support_and_query() {
    let observe=frame(&[s::<CancellationToken<'_>>()],&[s::<bool>()],s::<Result<()>>(),true);
    let read=frame(&[s::<&[u64]>(),s::<usize>()],&[s::<Option<&u64>>(),s::<u64>()],s::<Result<u64>>(),true);
    let slot=frame(&[s::<M>(),s::<usize>()],&[s::<Option<&mut u64>>(),s::<&mut u64>()],s::<Result<&mut u64>>(),true);
    let write=frame(&[s::<M>(),s::<usize>(),s::<u64>()],&[s::<Result<&mut u64>>(),s::<&mut u64>()],s::<Result<()>>(),true);
    let to64=frame(&[s::<usize>()],&[s::<Option<u64>>(),s::<u64>()],s::<Result<u64>>(),true);
    let tousize=frame(&[s::<u64>()],&[s::<Option<usize>>(),s::<usize>()],s::<Result<usize>>(),true);
    let add=frame(&[2*s::<u64>()],&[s::<Option<u64>>(),s::<u64>()],s::<Result<u64>>(),true);
    let build_parameters=[s::<&Source>(),s::<&mut LoanBuffer<'_,u64>>(),s::<CancellationToken<'_>>()];
    let build_state=[2*s::<Result<()>>(),s::<&V>(),s::<&E>(),2*s::<u64>(),s::<Result<Layout>>(),s::<Layout>(),
        2*s::<usize>(),s::<bool>(),s::<M>(),s::<Result<P5>>(),s::<P5>(),5*s::<M>()];
    let build=frame(&build_parameters,&build_state,s::<Result<()>>(),true);
    let loop_state=[s::<usize>(),s::<Result<bool>>(),s::<bool>()];
    let copy_loop=frame(&[s::<&Source>(),3*s::<M>(),s::<CancellationToken<'_>>()],&loop_state,s::<Result<()>>(),true);
    let prefix_loop=frame(&[s::<M>(),s::<u64>(),s::<CancellationToken<'_>>()],
        &[s::<usize>(),s::<u64>(),s::<Result<bool>>(),s::<bool>()],s::<Result<()>>(),true);
    let reverse_loop=frame(&[s::<&[u64]>(),2*s::<M>(),s::<CancellationToken<'_>>()],&loop_state,s::<Result<()>>(),true);
    let restore_loop=frame(&[s::<M>(),s::<u64>(),s::<CancellationToken<'_>>()],&loop_state,s::<Result<()>>(),true);
    let copy_parameters=[s::<&Source>(),3*s::<M>(),s::<&mut usize>(),s::<CancellationToken<'_>>()];
    let copy_state=[s::<Result<()>>(),7*s::<usize>(),4*s::<bool>(),s::<&E>(),s::<Result<u64>>(),5*s::<u64>(),
        s::<Result<EP>>(),s::<EP>(),s::<Result<VP>>(),2*s::<VP>(),s::<Result<usize>>(),
        3*s::<Result<&mut u64>>(),3*s::<&mut u64>()];
    let copy_step=frame(&copy_parameters,&copy_state,s::<Result<bool>>(),true);
    let prefix_parameters=[s::<M>(),s::<u64>(),s::<&mut usize>(),s::<&mut u64>(),s::<CancellationToken<'_>>()];
    let prefix_state=[s::<Result<()>>(),7*s::<usize>(),4*s::<bool>(),3*s::<u64>(),s::<Result<u64>>(),
        s::<Result<&mut u64>>(),s::<&mut u64>()];
    let prefix_step=frame(&prefix_parameters,&prefix_state,s::<Result<bool>>(),true);
    let reverse_parameters=[s::<&[u64]>(),2*s::<M>(),s::<&mut usize>(),s::<CancellationToken<'_>>()];
    let reverse_state=[s::<Result<()>>(),10*s::<usize>(),4*s::<bool>(),s::<Result<u64>>(),s::<Result<usize>>(),
        4*s::<u64>(),2*s::<Result<&mut u64>>(),2*s::<&mut u64>()];
    let reverse_step=frame(&reverse_parameters,&reverse_state,s::<Result<bool>>(),true);
    let restore_parameters=[s::<M>(),s::<u64>(),s::<&mut usize>(),s::<CancellationToken<'_>>()];
    let restore_state=[s::<Result<()>>(),7*s::<usize>(),5*s::<bool>(),s::<u64>(),s::<Result<u64>>(),
        s::<Result<&mut u64>>(),s::<&mut u64>()];
    let restore_step=frame(&restore_parameters,&restore_state,s::<Result<bool>>(),true);
    let get_mut=frame(&[s::<M>(),s::<usize>()],&[],s::<Option<&mut u64>>(),false);
    let query_frame=frame(&[],&[s::<Error>(),s::<Result<u64>>(),s::<Option<u64>>(),4*s::<u64>(),s::<bool>()],s::<Result<u64>>(),true);
    for (name,actual,expected) in [
        ("observe",frames::observe(),observe),("read",frames::read64(),read),("slot",frames::slot(),slot),
        ("write",frames::write64(),write),("to64",frames::to_u64(),to64),("tousize",frames::to_usize(),tousize),
        ("add",frames::add64(),add),("build",frames::build(),build),("copy_loop",frames::copy_loop(),copy_loop),
        ("prefix_loop",frames::prefix_loop(),prefix_loop),("reverse_loop",frames::reverse_loop(),reverse_loop),
        ("restore_loop",frames::restore_loop(),restore_loop),("copy_step",frames::copy_step(),copy_step),
        ("prefix_step",frames::prefix_step(),prefix_step),("reverse_step",frames::reverse_step(),reverse_step),
        ("restore_step",frames::restore_step(),restore_step),("get_mut",frames::get_mut(),get_mut),("query",frames::query(),query_frame),
    ] { assert_eq!(actual.map(u128::from),Some(expected),"完整新帧{name}"); }
    let p=paths::compute();
    let copy=build+copy_loop+copy_step+peak(&[observe,read,to64,tousize,add,slot]);
    let prefix=build+prefix_loop+prefix_step+peak(&[observe,read,add,slot]);
    let reverse=build+reverse_loop+reverse_step+peak(&[observe,read,tousize,to64,slot]);
    let restore=build+restore_loop+restore_step+peak(&[observe,read,slot]);
    let header=build+write+slot;
    let top_observe=build+observe;
    for (name,actual,expected) in [("copy",p.copy,copy),("prefix",p.prefix,prefix),("reverse",p.reverse,reverse),
        ("restore",p.restore,restore),("header",p.write_header,header),("observe",p.observe,top_observe),
        ("build",p.build,build),("query",p.query,query_frame)] {
        assert_eq!(actual.map(u128::from),Some(expected),"完整祖先路径{name}");
    }
    let parent=peak(&[copy,prefix,reverse,restore,header,top_observe,build,query_frame]);
    assert_eq!(query::PARENT_COST.map(u128::from),Some(parent));
    let schema=u64_schema_support_costs::<VertexKind,EdgeKind>().unwrap();
    let loan=u64_loan_write_support_costs().unwrap();
    let k=peak(&[u128::from(schema.scalar),u128::from(schema.domain),u128::from(loan.capacity),
        u128::from(loan.truncate),u128::from(loan.fill_to),u128::from(loan.as_mut_slice),get_mut]);
    assert_eq!(query::SUPPORT_COST.map(u128::from),Some(k));
    let g=u128::from(directed_topology_schema_control_cost().unwrap());
    let expected=parent+g.max(k);
    assert_eq!(u128::from(crate::directed_topology_producer_control_cost().unwrap()),expected);
    std::println!("C06B={expected}; A={parent}; G={g}; K={k}; Hbuild={build}; Hcopy_loop={copy_loop}; Hcopy_step={copy_step}; Hprefix_step={prefix_step}; Hreverse_step={reverse_step}; Hrestore_step={restore_step}; Hquery={query_frame}");
}

#[test]
fn real_parent_support_aggregates_reject_non_dominant_unknown_and_overflow() {
    let complete=paths::compute();
    assert!(complete.query.unwrap()<complete.copy.unwrap());
    let mut unknown=complete; unknown.query=None;
    assert_eq!(paths::aggregate(unknown),None);
    let mut overflow=complete; overflow.observe=sum(&[(1,Some(u64::MAX)),(1,Some(1))]);
    assert_eq!(paths::aggregate(overflow),None);
    overflow=complete; overflow.restore=sum(&[(2,Some(u64::MAX))]);
    assert_eq!(paths::aggregate(overflow),None);
    let schema=u64_schema_support_costs::<VertexKind,EdgeKind>();
    let loan=u64_loan_write_support_costs();
    assert_eq!(support::compute(None,loan),None);
    assert_eq!(support::compute(schema,None),None);
    assert_eq!(maximum(&[Some(999),None,Some(1)]),None);
    assert_eq!(sum(&[(0,None)]),None);
    assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(0))]),Some(u64::MAX));
}
