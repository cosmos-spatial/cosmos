//! 逐槽独立 u128 参考，不以生产项表充当 oracle。
extern crate std;
use core::mem::size_of;
use cosmos_foundation::{CancellationToken as T, Error, ErrorCode, Result as R};
use cosmos_graph_schema::{SourceTreeCandidateView as V, source_tree_schema_control_cost};
use cosmos_index::{U64KeySource as Src, u64_schema_support_costs, u8_bitmap_check_support_costs};
use cosmos_memory::{Bitmap, Building, Dirty, Frozen, LoanBuffer, MarkOutcome, OwnedBuffer, Ready,
    shared_query_control_cost, shared_query_planning_control_cost};
use cosmos_runtime::{BudgetedBuffer, resource_entry_control_cost, two_buffer_control_cost};
use super::super::CheckedSourceTree as Ck;
use super::{arithmetic::{sum,maximum},frames,owner_frames,parent,support,query};
struct Kind;
type F = BudgetedBuffer<'static,u64,Frozen>;
type B8 = BudgetedBuffer<'static,u8,Building>;
type L8 = LoanBuffer<'static,u8>;
type D = Bitmap<'static,Dirty>;
type Rd = Bitmap<'static,Ready>;
type CK = Ck<'static,'static,'static,Kind>;
type S = Src<'static,Kind>;
type View = V<'static,'static,'static,Kind>;
type CR = core::result::Result<CK,(Error,F)>;
type PR = core::result::Result<D,(Error,L8)>;
type RR = core::result::Result<Rd,(Error,D)>;
fn s<X>() -> u128 {size_of::<X>() as u128}

#[test]
fn independent_24_complete_frames_full_support_and_actual_quote() {
    let check=s::<&S>()+s::<F>()+s::<B8>()+s::<T<'_>>()+s::<&F>()+s::<&mut B8>()+s::<R<()>>()+s::<CR>()+s::<CR>()+s::<Error>();
    let finish=s::<&S>()+s::<F>()+s::<B8>()+s::<R<()>>()+s::<T<'_>>()+s::<Error>()+s::<(Error,F)>()+s::<CR>()+s::<CR>()+s::<Error>();
    let handoff=s::<&S>()+s::<F>()+s::<T<'_>>()+s::<R<()>>()+s::<Error>()+s::<(Error,F)>()+s::<CK>()+s::<CR>()+s::<Error>();
    let verify=s::<&S>()+s::<&F>()+s::<&mut B8>()+s::<T<'_>>()
        +s::<R<()>>()+s::<&[u64]>()+s::<R<View>>()+s::<View>()+s::<&View>()+s::<R<()>>()
        +s::<R<()>>()+s::<Error>()+s::<Error>();
    let verify_view=s::<&S>()+s::<&View>()+s::<&mut B8>()+s::<T<'_>>()
        +s::<R<()>>()+s::<u64>()+s::<usize>()+s::<R<u64>>()+s::<u64>()+s::<u64>()+s::<bool>()+s::<u64>()
        +s::<R<Rd>>()+s::<Rd>()+s::<&mut Rd>()+s::<R<()>>()+s::<Error>()+s::<Error>();
    let prepare=s::<&mut B8>()+s::<u64>()+s::<T<'_>>()+s::<L8>()+s::<PR>()+s::<D>()+s::<D>()
        +s::<(Error,L8)>()+s::<Error>()+s::<L8>()+s::<RR>()+s::<Rd>()+s::<Rd>()
        +s::<(Error,D)>()+s::<Error>()+s::<D>()+s::<R<Rd>>()+s::<Error>();
    let scan_loop=s::<&View>()+3*s::<u64>()+s::<&mut Rd>()+s::<T<'_>>()+s::<usize>()+s::<&mut usize>()+s::<&mut Rd>()+s::<R<bool>>()+s::<bool>()+s::<R<()>>()+s::<Error>();
    let step=s::<&View>()+3*s::<u64>()+s::<&mut Rd>()+s::<&mut usize>()+s::<T<'_>>()+s::<R<()>>()+5*s::<usize>()+5*s::<bool>()+s::<R<u64>>()+3*s::<u64>()+s::<R<bool>>()+s::<Error>();
    let branch=4*s::<u64>()+s::<&mut Rd>()+s::<bool>()+2*s::<u64>()+s::<R<()>>()+s::<R<()>>()+s::<Error>();
    let leaf=3*s::<u64>()+s::<&mut Rd>()+s::<bool>()+s::<R<u64>>()+s::<u64>()+s::<R<()>>()+s::<R<()>>()+s::<Error>();
    let mark=s::<&mut Rd>()+s::<u64>()+s::<R<MarkOutcome>>()+s::<MarkOutcome>()+s::<R<()>>()+s::<Error>();
    let packed=s::<&CK>()+s::<&S>()+2*s::<*const S>()+s::<bool>()+s::<&F>()+s::<&[u64]>()+s::<R<&[u64]>>()+s::<Error>();
    let to_u64=s::<usize>()+s::<Error>()+s::<Option<u64>>()+s::<R<u64>>()+s::<R<u64>>()+s::<Error>();
    let add64=2*s::<u64>()+s::<Error>()+s::<Option<u64>>()+s::<R<u64>>()+s::<R<u64>>()+s::<Error>();
    let observe=s::<T<'_>>()+s::<bool>()+s::<R<()>>()+s::<Error>();
    let slice=s::<&F>()+s::<&OwnedBuffer<u64,Frozen>>()+s::<&[u64]>()+s::<&[u64]>();
    let drops=[s::<B8>()+s::<()>(),s::<F>()+s::<()>(),s::<CK>()+s::<()>(),s::<L8>()+s::<()>(),s::<D>()+s::<()>(),s::<Rd>()+s::<()>()];
    let query_frame=s::<Error>()+s::<R<u64>>()+7*s::<u64>()+s::<Option<u64>>()+s::<R<u64>>()+s::<R<u64>>()+s::<Error>();
    let combine=7*s::<u64>()+s::<Error>()+s::<u64>()+s::<bool>()+s::<Option<u64>>()+s::<R<u64>>()+s::<R<u64>>()+s::<Error>();
    let expected=[check,finish,handoff,verify,verify_view,prepare,scan_loop,step,branch,leaf,mark,packed,to_u64,add64,observe,slice,
        drops[0],drops[1],drops[2],drops[3],drops[4],drops[5],query_frame,combine];
    let actual=[frames::check::<Kind>(),frames::finish::<Kind>(),frames::handoff::<Kind>(),frames::verify::<Kind>(),frames::verify_view::<Kind>(),
        frames::prepare(),frames::scan_loop::<Kind>(),frames::step::<Kind>(),frames::branch(),frames::leaf(),frames::mark(),
        frames::packed::<Kind>(),frames::to_u64(),frames::add64(),frames::observe(),owner_frames::slice(),
        owner_frames::drops::<Kind>()[0],owner_frames::drops::<Kind>()[1],owner_frames::drops::<Kind>()[2],
        owner_frames::drops::<Kind>()[3],owner_frames::drops::<Kind>()[4],owner_frames::drops::<Kind>()[5],owner_frames::query(),owner_frames::combine()];
    for (i,(a,e)) in actual.into_iter().zip(expected).enumerate() {assert_eq!(a.unwrap() as u128,e,"父帧槽{i}");}
    let a:u128=expected.into_iter().sum();assert_eq!(parent::compute::<Kind>().unwrap() as u128,a);
    const BITMAP:Option<cosmos_index::U8BitmapCheckSupportCosts>=u8_bitmap_check_support_costs();
    const SCHEMA:Option<cosmos_index::U64SchemaSupportCosts>=u64_schema_support_costs::<Kind,Kind>();
    let b=BITMAP.unwrap();let sc=SCHEMA.unwrap();
    let k=[b.bytes,b.prepare,b.reset,b.mark,b.layout,b.two_buffer_cost_query,sc.scalar,sc.two_buffer_cost_query,
        shared_query_planning_control_cost().unwrap(),(2*s::<*const S>()+s::<bool>()) as u64].into_iter().max().unwrap();
    assert_eq!(support::quote::<Kind>().unwrap(),k);
    let schema=source_tree_schema_control_cost::<Kind>().unwrap();let memory=shared_query_control_cost::<u64>().unwrap();
    let e64=two_buffer_control_cost::<u64>().unwrap();let e8=two_buffer_control_cost::<u8>().unwrap();let entry=resource_entry_control_cost::<u8>().unwrap();
    let c=query::source_tree_checker_control_cost::<Kind>().unwrap();
    assert_eq!(c as u128,a+[schema,memory,e64,e8,entry,k].into_iter().max().unwrap() as u128);
    std::println!("24H={expected:?}; A07C={a} K07C={k} C07A={schema} M64={memory} E64={e64} E8={e8} C03E8={entry} C07C={c}");
}

#[test]
fn actual_const_unknown_non_dominant_zero_times_none_and_overflow() {
    const ORIGINAL:[(u64,Option<u64>);24]=parent::terms::<Kind>();
    for index in 0..ORIGINAL.len(){let mut changed=ORIGINAL;changed[index].1=None;assert_eq!(sum(&changed),None);}
    assert_eq!(sum(&[(0,None)]),None);assert_eq!(sum(&[(2,Some(u64::MAX))]),None);
    assert_eq!(sum(&[(1,Some(u64::MAX)),(1,Some(1))]),None);
    assert_eq!(maximum(&[Some(u64::MAX),None]),None);
    assert_eq!(support::compute(None,u64_schema_support_costs::<Kind,Kind>(),Some(0),Some(0)),None);
    assert_eq!(support::compute(u8_bitmap_check_support_costs(),None,Some(0),Some(0)),None);
    assert_eq!(support::compute(u8_bitmap_check_support_costs(),u64_schema_support_costs::<Kind,Kind>(),None,Some(0)),None);
    assert_eq!(support::compute(u8_bitmap_check_support_costs(),u64_schema_support_costs::<Kind,Kind>(),Some(0),None),None);
    assert_eq!(query::combine(1,2,3,4,5,7,6),Ok(13));
    let error=Err(Error::new(ErrorCode::RepresentationCapacityExceeded));
    assert_eq!(query::combine(0,0,0,0,0,u64::MAX,1),error);
    assert_eq!(query::combine(u64::MAX,0,0,0,0,1,0),error);
}

#[test]
fn generic_cost_accepts_non_static_non_copy_key_kind() {
    struct Borrowed<'a>{_value:&'a u64}
    fn query<'a>(value:&'a u64)->u64 {let _kind=Borrowed{_value:value};query::source_tree_checker_control_cost::<Borrowed<'a>>().unwrap()}
    let local=3;assert_eq!(query(&local),query::source_tree_checker_control_cost::<Kind>().unwrap());
}
