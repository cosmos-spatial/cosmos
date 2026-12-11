//! 独立u128逐槽参考；预期值不由生产项表生成。
extern crate std;
use core::mem::size_of;
use cosmos_foundation::{CancellationToken as T,Error,ErrorCode,Result as R};
use cosmos_graph_checker::{CheckedSourceTree as C,source_tree_checker_control_cost};
use cosmos_graph_producer::source_tree_producer_control_cost;
use cosmos_graph_schema::SourceTreeLayout as L;
use cosmos_index::U64KeySource;
use cosmos_memory::{BufferLayout,Building,Frozen,LoanBuffer};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,resource_entry_control_cost};
use super::{frames,parent,query,arithmetic::sum};
struct Kind;
type Src=U64KeySource<'static,Kind>;
type Ck=C<'static,'static,'static,Kind>;
type X64=BufferLayout<u64>;type X8=BufferLayout<u8>;type Plan=(L,X8);
type B64=BudgetedBuffer<'static,u64,Building>;type B8=BudgetedBuffer<'static,u8,Building>;
type F=BudgetedBuffer<'static,u64,Frozen>;type Loan=LoanBuffer<'static,u64>;
type FR=core::result::Result<F,(Error,B64)>;type CR=core::result::Result<Ck,(Error,F)>;
fn s<X>() -> u128 {size_of::<X>() as u128}

#[test]
fn independent_10_production_frames_and_real_query_chain() {
    let build=s::<&Src>()+s::<&ResourceLedger>()+s::<T<'_>>()+s::<R<()>>()+s::<u64>()
        +s::<R<Plan>>()+s::<Plan>()+s::<L>()+s::<X8>()+s::<R<F>>()+s::<F>()+s::<R<Ck>>()+s::<R<Ck>>()+s::<Error>();
    let plan=s::<u64>()+s::<R<L>>()+s::<L>()+s::<&L>()+s::<usize>()+s::<R<u64>>()
        +4*s::<u64>()+s::<bool>()+s::<R<usize>>()+s::<usize>()+s::<R<X8>>()+s::<X8>()+s::<Plan>()+s::<R<Plan>>()+s::<Error>();
    let produce=s::<&Src>()+s::<L>()+s::<&ResourceLedger>()+s::<T<'_>>()+s::<&L>()+s::<X64>()
        +s::<R<B64>>()+s::<B64>()+s::<&mut B64>()+s::<Loan>()+s::<&mut Loan>()+2*s::<R<()>>()
        +s::<Error>()+s::<usize>()+s::<FR>()+s::<F>()+s::<(Error,B64)>()+s::<Error>()+s::<B64>()+s::<R<F>>()+s::<Error>();
    let check=s::<&Src>()+s::<F>()+s::<X8>()+s::<&ResourceLedger>()+s::<T<'_>>()+s::<R<()>>()
        +s::<Error>()+s::<R<B8>>()+2*s::<B8>()+s::<Error>()+s::<CR>()+s::<Ck>()+s::<(Error,F)>()
        +s::<Error>()+s::<F>()+s::<R<Ck>>()+s::<Error>();
    let observe=s::<T<'_>>()+s::<bool>()+s::<R<()>>()+s::<Error>();
    let to_u64=s::<usize>()+s::<Error>()+s::<Option<u64>>()+s::<R<u64>>()+s::<R<u64>>()+s::<Error>();
    let add64=2*s::<u64>()+s::<Error>()+s::<Option<u64>>()+s::<R<u64>>()+s::<R<u64>>()+s::<Error>();
    let query_frame=s::<Error>()+s::<R<u64>>()+4*s::<u64>()+s::<Option<u64>>()+s::<R<u64>>()+s::<R<u64>>()+s::<Error>();
    let combine=4*s::<u64>()+s::<Error>()+s::<u64>()+s::<bool>()+s::<Option<u64>>()+s::<R<u64>>()+s::<R<u64>>()+s::<Error>();
    let drop_building=s::<B64>()+s::<()>();
    let expected=[build,plan,produce,check,observe,to_u64,add64,query_frame,combine,drop_building];
    let actual=[frames::build::<Kind>(),frames::plan(),frames::produce::<Kind>(),frames::check::<Kind>(),
        frames::observe(),frames::to_u64(),frames::add64(),frames::query(),frames::combine(),frames::drop_building()];
    for (i,(a,e)) in actual.into_iter().zip(expected).enumerate(){assert_eq!(a.unwrap() as u128,e,"生产父{i}");}
    let a:u128=expected.into_iter().sum();
    assert_eq!(parent::compute::<Kind>().unwrap() as u128,a);
    let b=source_tree_producer_control_cost::<Kind>().unwrap();
    let c=source_tree_checker_control_cost::<Kind>().unwrap();
    let entry=resource_entry_control_cost::<u64>().unwrap();
    let quote=query::source_tree_build_checked_control_cost::<Kind>().unwrap();
    assert_eq!(quote as u128,a+b.max(c).max(entry) as u128);
    std::println!("生产10H={expected:?} A07E={a} C07B={b} C07C={c} C03E64={entry} C07E={quote}");
}

const fn rejects_every_unknown_parent() -> bool {
    let original=parent::terms::<Kind>();let mut i=0;
    while i<original.len(){let mut changed=original;changed[i].1=None;if sum(&changed).is_some(){return false;}i+=1;}
    true
}
#[test]
fn actual_const_unknown_zero_none_overflow_and_dynamic_combine() {
    const UNKNOWN:bool=rejects_every_unknown_parent();
    const ZERO_NONE:Option<u64>=sum(&[(0,None)]);
    const NON_DOMINANT:Option<u64>=sum(&[(1,Some(u64::MAX)),(0,None)]);
    const MUL:Option<u64>=sum(&[(2,Some(u64::MAX))]);
    const ADD:Option<u64>=sum(&[(1,Some(u64::MAX)),(1,Some(1))]);
    assert!(UNKNOWN);assert_eq!([ZERO_NONE,NON_DOMINANT,MUL,ADD],[None;4]);
    assert_eq!(query::combine(1,3,2,7),Ok(10));
    assert_eq!(query::combine(1,2,4,7),Ok(11));
    assert_eq!(query::combine(4,3,2,7),Ok(11));
    let overflow=Err(Error::new(ErrorCode::RepresentationCapacityExceeded));
    assert_eq!(query::combine(0,0,1,u64::MAX),overflow);
    assert_eq!(query::combine(u64::MAX,0,0,1),overflow);
}
