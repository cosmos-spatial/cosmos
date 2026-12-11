//! 宿主十父独立u128参考；不消费宿主项表生成预期。
extern crate std;
use core::mem::size_of;
use cosmos_foundation::{CancellationToken as T,Error,Result as R};
use cosmos_graph_checker::{CheckedSourceTree,SourceTreeNodePosition,SourceTreeNodeKind,source_tree_read_control_cost};
use cosmos_graph_schema::SourceTreeLayout as L;
use cosmos_index::{U64KeySource,Position};
use cosmos_memory::BufferLayout;
use cosmos_runtime::{ResourceLedger as Ledger,LedgerSnapshot as Snapshot};
use super::{Counts,Outcome,cost,driver::{self,Kind}};
use super::super::{source_tree_build_checked_control_cost,cost::arithmetic::sum};
type Src=U64KeySource<'static,Kind>;type C=CheckedSourceTree<'static,'static,'static,Kind>;
type P=SourceTreeNodePosition<'static,'static,'static,'static,Kind>;
type J=SourceTreeNodeKind<'static,'static,'static,'static,Kind>;type SP=Position<'static,Kind>;
type X64=BufferLayout<u64>;type X8=BufferLayout<u8>;type Plan=(L,X8);
fn s<X>() -> u128 {size_of::<X>() as u128}

#[test]
fn independent_10_host_frames_and_complete_control() {
    let outer=s::<&[u64]>()+s::<u64>()+s::<T<'_>>()+s::<R<()>>()+s::<Error>()+2*s::<usize>()
        +s::<R<u64>>()+s::<Option<u64>>()+15*s::<u64>()+s::<bool>()+s::<R<Src>>()+s::<Src>()+s::<&Src>()
        +s::<R<Plan>>()+s::<Plan>()+s::<L>()+s::<X8>()+s::<&L>()+s::<X64>()+s::<&X64>()+s::<&X8>()
        +s::<R<Ledger>>()+s::<Ledger>()+s::<&Ledger>()+s::<R<Counts>>()+s::<R<Outcome>>()+s::<R<Outcome>>()+s::<Error>();
    let run=s::<&Src>()+s::<&[u64]>()+s::<&Ledger>()+s::<T<'_>>()+s::<R<C>>()+s::<C>()+s::<R<Counts>>()+s::<R<Counts>>()+s::<Error>();
    let consume=s::<&Src>()+s::<&[u64]>()+s::<C>()+s::<T<'_>>()+s::<&C>()+s::<R<Counts>>()+s::<R<Counts>>()+s::<Error>();
    let scan=s::<&C>()+s::<&Src>()+s::<&[u64]>()+s::<T<'_>>()+s::<R<()>>()+s::<R<&[u64]>>()+s::<&[u64]>()
        +s::<R<usize>>()+s::<usize>()+s::<u64>()+s::<usize>()+s::<u64>()+s::<&mut usize>()+s::<&mut u64>()
        +s::<R<bool>>()+2*s::<bool>()+s::<R<u64>>()+s::<u64>()+s::<Counts>()+s::<R<Counts>>()+s::<Error>();
    let step=s::<&C>()+s::<&Src>()+s::<&[u64]>()+s::<u64>()+s::<usize>()+s::<&mut usize>()+s::<&mut u64>()+s::<T<'_>>()
        +s::<R<()>>()+4*s::<usize>()+4*s::<bool>()+s::<R<P>>()+s::<P>()+s::<R<J>>()+s::<J>()+s::<SP>()+s::<R<bool>>()+s::<Error>();
    let leaf=s::<&Src>()+s::<&[u64]>()+s::<SP>()+s::<R<u64>>()+3*s::<u64>()+s::<R<usize>>()+s::<usize>()+s::<bool>()+s::<R<()>>()+s::<Error>();
    let reference_index=s::<u64>()+s::<Option<usize>>()+s::<usize>()+s::<R<usize>>()+s::<Error>();
    let reference_read=s::<&[u64]>()+s::<usize>()+s::<Option<&u64>>()+s::<u64>()+s::<R<u64>>()+s::<Error>();
    let finish=s::<R<Counts>>()+s::<&Ledger>()+s::<T<'_>>()+s::<R<()>>()+s::<R<Counts>>()+s::<Error>()+s::<Counts>()
        +s::<R<()>>()+s::<Error>()+s::<Snapshot>()+s::<Outcome>()+s::<R<Outcome>>()+s::<Error>();
    let drop_source=s::<Src>()+s::<()>();
    let expected=[outer,run,consume,scan,step,leaf,reference_index,reference_read,finish,drop_source];
    let actual=[cost::outer::<Kind>(),cost::run::<Kind>(),cost::consume::<Kind>(),cost::scan::<Kind>(),cost::step::<Kind>(),
        cost::leaf::<Kind>(),cost::reference_index(),cost::reference_read(),cost::finish(),cost::drop_source::<Kind>()];
    for (i,(a,e)) in actual.into_iter().zip(expected).enumerate(){assert_eq!(a.unwrap() as u128,e,"宿主父{i}");}
    let a:u128=expected.into_iter().sum();assert_eq!(cost::parent::<Kind>().unwrap() as u128,a);
    let build=source_tree_build_checked_control_cost::<Kind>().unwrap();
    let read=source_tree_read_control_cost::<Kind>().unwrap();
    assert_eq!(driver::control() as u128,a+build.max(read) as u128);
    std::println!("宿主10H={expected:?} Ahost={a} C07E={build} C07D={read} E={}",driver::control());
}

const fn rejects_every_unknown_host() -> bool {
    let original=cost::terms::<Kind>();let mut i=0;
    while i<original.len(){let mut changed=original;changed[i].1=None;if sum(&changed).is_some(){return false;}i+=1;}
    true
}
#[test]
fn actual_host_const_unknown_non_dominant_zero_none_and_overflow() {
    const UNKNOWN:bool=rejects_every_unknown_host();
    const ZERO_NONE:Option<u64>=sum(&[(0,None)]);
    const NON_DOMINANT:Option<u64>=sum(&[(1,Some(u64::MAX)),(0,None)]);
    const MUL:Option<u64>=sum(&[(2,Some(u64::MAX))]);
    const ADD:Option<u64>=sum(&[(1,Some(u64::MAX)),(1,Some(1))]);
    assert!(UNKNOWN);assert_eq!([ZERO_NONE,NON_DOMINANT,MUL,ADD],[None;4]);
}
