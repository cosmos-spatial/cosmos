//! 独立u128逐槽参考，不消费生产项表作为预期值。
extern crate std;
use core::mem::size_of;
use cosmos_foundation::{CancellationToken as T, Error, ErrorCode, Result as R};
use cosmos_graph_schema::{SourceTreeCandidateView as V, source_tree_schema_control_cost};
use cosmos_index::{Position as SP, U64KeySource as Src, u64_schema_support_costs};
use cosmos_memory::{Frozen, OwnedBuffer, shared_query_control_cost, shared_query_planning_control_cost};
use cosmos_runtime::BudgetedBuffer;
use super::super::{CheckedSourceTree as C, SourceTreeNodePosition as P, SourceTreeNodeKind as J};
use super::{arithmetic::{sum, maximum}, frames, parent, support, query};
struct Kind;
type CK = C<'static,'static,'static,Kind>;
type S = Src<'static,Kind>;
type View = V<'static,'static,'static,Kind>;
type Pos = P<'static,'static,'static,'static,Kind>;
type Node = J<'static,'static,'static,'static,Kind>;
type SourcePos = SP<'static,Kind>;
type F = BudgetedBuffer<'static,u64,Frozen>;
fn s<X>() -> u128 { size_of::<X>() as u128 }

#[test]
fn independent_11_complete_frames_actual_support_and_query() {
    let view=s::<&CK>()+s::<&S>()+s::<&F>()+s::<&[u64]>()+s::<T<'_>>()
        +s::<R<View>>()+s::<View>()+s::<Error>()+s::<R<View>>()+s::<Error>();
    let count=s::<&CK>()+s::<R<View>>()+s::<View>()+s::<&View>()+s::<usize>()+s::<R<usize>>()+s::<Error>();
    let position=s::<&CK>()+s::<usize>()+s::<R<usize>>()+s::<usize>()+s::<bool>()+s::<Pos>()+s::<R<Pos>>()+s::<Error>();
    let read=s::<&CK>()+s::<Pos>()+2*s::<*const CK>()+2*s::<*const ()>()+s::<bool>()
        +s::<usize>()+s::<R<View>>()+s::<View>()+s::<&View>()+s::<usize>()+s::<bool>()
        +s::<R<u64>>()+2*s::<u64>()+s::<bool>()+s::<&S>()+s::<R<SourcePos>>()+s::<SourcePos>()
        +s::<R<usize>>()+2*s::<usize>()+2*s::<Pos>()+s::<Node>()+s::<R<Node>>()+s::<Error>();
    let to_node=s::<u64>()+s::<Option<usize>>()+s::<usize>()+s::<R<usize>>()+s::<Error>();
    let index=s::<Pos>()+s::<usize>()+s::<Error>();
    let clone=s::<&Pos>()+s::<Pos>()+s::<Pos>()+s::<Error>();
    let query_frame=s::<Error>()+s::<R<u64>>()+4*s::<u64>()+s::<Option<u64>>()+s::<R<u64>>()+s::<R<u64>>()+s::<Error>();
    let combine=4*s::<u64>()+s::<Error>()+s::<u64>()+s::<bool>()+s::<Option<u64>>()+s::<R<u64>>()+s::<R<u64>>()+s::<Error>();
    let slice=s::<&F>()+s::<&OwnedBuffer<u64,Frozen>>()+2*s::<&[u64]>();
    let ptr_eq=2*s::<*const ()>()+s::<bool>();
    let expected=[view,count,position,read,to_node,index,clone,query_frame,combine,slice,ptr_eq];
    let actual=[frames::view::<Kind>(),frames::count::<Kind>(),frames::position::<Kind>(),frames::read::<Kind>(),
        frames::to_node_index(),frames::index::<Kind>(),frames::clone::<Kind>(),frames::query(),frames::combine(),frames::slice(),frames::ptr_eq()];
    for (i,(a,e)) in actual.into_iter().zip(expected).enumerate() { assert_eq!(a.unwrap() as u128,e,"读取父帧{i}"); }
    let a:u128=expected.into_iter().sum();
    assert_eq!(parent::compute::<Kind>().unwrap() as u128,a);
    const SC:Option<cosmos_index::U64SchemaSupportCosts>=u64_schema_support_costs::<Kind,Kind>();
    let sc=SC.unwrap();
    let k=sc.scalar.max(shared_query_planning_control_cost().unwrap());
    assert_eq!(support::quote::<Kind>().unwrap(),k);
    let schema=source_tree_schema_control_cost::<Kind>().unwrap();
    let memory=shared_query_control_cost::<u64>().unwrap();
    let c=query::source_tree_read_control_cost::<Kind>().unwrap();
    assert_eq!(c as u128,a+schema.max(memory).max(k) as u128);
    std::println!("11H={expected:?}; A07D={a} K07D={k} C07A={schema} M64={memory} C07D={c}");
}

#[test]
fn actual_const_unknown_non_dominant_zero_none_and_overflow() {
    const ORIGINAL:[(u64,Option<u64>);11]=parent::terms::<Kind>();
    for i in 0..ORIGINAL.len() { let mut changed=ORIGINAL;changed[i].1=None;assert_eq!(sum(&changed),None); }
    assert_eq!(sum(&[(0,None)]),None);
    assert_eq!(sum(&[(2,Some(u64::MAX))]),None);
    assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);
    assert_eq!(maximum(&[Some(u64::MAX),None]),None);
    assert_eq!(support::compute(None,Some(0)),None);
    assert_eq!(support::compute(u64_schema_support_costs::<Kind,Kind>(),None),None);
    assert_eq!(query::combine(1,2,7,6),Ok(13));
    let overflow=Err(Error::new(ErrorCode::RepresentationCapacityExceeded));
    assert_eq!(query::combine(0,0,u64::MAX,1),overflow);
    assert_eq!(query::combine(u64::MAX,0,1,0),overflow);
}

#[test]
fn non_static_non_copy_key_kind_has_same_quote() {
    struct Borrowed<'a>{_value:&'a u64}
    fn read_cost<'a>(value:&'a u64)->u64 {
        let _kind=Borrowed{_value:value};
        query::source_tree_read_control_cost::<Borrowed<'a>>().unwrap()
    }
    let value=3;
    assert_eq!(read_cost(&value),query::source_tree_read_control_cost::<Kind>().unwrap());
}
