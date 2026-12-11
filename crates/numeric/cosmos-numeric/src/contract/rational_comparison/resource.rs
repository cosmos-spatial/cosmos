//! 普通单owner/Loan比较：完整backing、D真实归还及独立费用/失败边界。
mod cost;
mod host;
mod reference;
mod run;
mod split;
use crate::IntegerSign;
use cosmos_foundation::{CancellationState,ErrorCode,Result};
use cosmos_runtime::LedgerState;
use core::{cmp::Ordering,mem::size_of};
use host::{Out,compare_round_trip};
use super::prepare::normalized;
fn code<T>(r:Result<T>,c:ErrorCode) {
    match r {Err(e)=>{assert_eq!(e.code,c);assert_eq!((e.stage,e.input_index),(None,None));},Ok(_)=>panic!("必须返回指定原错")}
}
fn snapshot(out:&Out,arrays:u64,d:u64,peak:u64) {
    let runtime=cosmos_runtime::two_buffer_control_cost::<u32>().unwrap().max(cosmos_runtime::resource_entry_control_cost::<u32>().unwrap());
    assert_eq!(out.1.state,LedgerState::Sealed);assert_eq!(out.1.pending,0);assert_eq!(out.1.used,out.1.exit);
    assert_eq!(u128::from(out.1.exit),reference::model()[4]+u128::from(runtime));
    assert_eq!(out.1.borrowed,arrays+size_of::<CancellationState>() as u64);
    assert_eq!(out.1.limit,out.1.borrowed+out.1.exit+d);
    assert_eq!(out.1.high_water,out.1.borrowed+out.1.exit+peak);
}
#[test]
fn full_single_owner_exact_and_shortcuts_release_before_seal() {
    for (n,ns,m,ms,expected) in [(&[2][..],IntegerSign::Positive,&[3][..],IntegerSign::Positive,Ordering::Greater),
        (&[][..],IntegerSign::Zero,&[3][..],IntegerSign::Positive,Ordering::Less),
        (&[2][..],IntegerSign::Negative,&[3][..],IntegerSign::Positive,Ordering::Less)] {
        // 四份真实完整backing互不交，长度必须在normalize借出前取得；零也保留四字分子backing。
        let mut ln=[u32::MAX;4];let mut ld=[u32::MAX];let mut rn=[u32::MAX];let mut rd=[u32::MAX];
        let (lrn,lrd,rrn,rrd)=(ln.len(),ld.len(),rn.len(),rd.len());
        let left=normalized(n,ns,&[3],&mut ln,&mut ld);let right=normalized(m,ms,&[5],&mut rn,&mut rd);
        let state=CancellationState::new();
        let out=compare_round_trip(left,right,lrn,lrd,rrn,rrd,&state,0).unwrap();
        assert_eq!(out.0,Ok(expected));snapshot(&out,28,8,8);assert_eq!(out.1.reserved,out.1.limit);
        std::println!("RBF08L_RESOURCE {:?}",out.1);
    }
}
#[test]
fn budget_one_byte_short_releases_pending_and_keeps_original_error() {
    let mut ln=[0];let mut ld=[0];let mut rn=[0];let mut rd=[0];
    let (lrn,lrd,rrn,rrd)=(ln.len(),ld.len(),rn.len(),rd.len());
    let left=normalized(&[2],IntegerSign::Positive,&[3],&mut ln,&mut ld);
    let right=normalized(&[3],IntegerSign::Positive,&[5],&mut rn,&mut rd);
    let state=CancellationState::new();
    let out=compare_round_trip(left,right,lrn,lrd,rrn,rrd,&state,1).unwrap();
    code(out.0,ErrorCode::BudgetExceeded);snapshot(&out,16,8,0);assert_eq!(out.1.reserved,out.1.limit-1);
    std::println!("RBF08L_BUDGET {:?}",out.1);
}
#[test]
fn precancel_and_outer_size_overflow_never_fabricate_snapshot() {
    for cancelled in [false,true] {
        let mut ln=[0];let mut ld=[0];let mut rn=[0];let mut rd=[0];
        let (lrn,lrd,rrn,rrd)=(ln.len(),ld.len(),rn.len(),rd.len());
        let left=normalized(&[2],IntegerSign::Positive,&[3],&mut ln,&mut ld);
        let right=normalized(&[3],IntegerSign::Positive,&[5],&mut rn,&mut rd);
        let state=CancellationState::new();if cancelled {state.request_cancel();}
        // 唯一故意非法retained用于外层拒绝，不作为任何成功预算证据。
        let huge=if cancelled {lrn} else {usize::MAX};
        code(compare_round_trip(left,right,huge,lrd,rrn,rrd,&state,0),
            if cancelled {ErrorCode::Cancelled} else {ErrorCode::RepresentationCapacityExceeded});
    }
}
#[test]
fn host_complete_fees_and_twelve_sources_are_strict() {
    let e=reference::model();let l=cost::inputs();
    const C:Option<u64>=cost::static_control();
    assert_eq!(C.map(u128::from),Some(e[4]));
    for (a,b) in [cost::std_split(&[]),cost::split_cost(&l),cost::run(&[Some(0);8]),cost::round(&[Some(0);13])]
        .into_iter().zip([e[0],e[1],e[2]-crate::cost::rational_comparison_contract::reference::model().all,e[3]]) {
        assert_eq!(a.map(u128::from),Some(b));
    }
    for i in 0..12 {
        let mut l=cost::inputs();
        match i {0=>l.error=None,1=>l.observe=None,2=>l.len=None,3=>l.numeric=None,4=>l.comparison=None,5=>l.loan=None,
            6=>l.to_u64=None,7=>l.binary=None,8=>l.layout_for=None,9=>l.layout_cap=None,10=>l.allocation=None,11=>l.query03b=None,_=>unreachable!()}
        assert_eq!(cost::compute(&l),None);
    }
    for i in 0..4 {let mut c=[Some(100000);4];c[i]=None;assert_eq!(cost::split(&c),None);}
    for i in 0..8 {let mut c=[Some(100000);8];c[i]=None;assert_eq!(cost::run(&c),None);}
    for i in 0..13 {let mut c=[Some(100000);13];c[i]=None;assert_eq!(cost::round(&c),None);}
    let held=cost::round(&[Some(0);13]).unwrap();
    let mut c=[Some(0);13];c[0]=Some(u64::MAX-held);assert_eq!(cost::round(&c),Some(u64::MAX));
    c[0]=Some(u64::MAX-held+1);assert_eq!(cost::round(&c),None);
    let runtime=cosmos_runtime::two_buffer_control_cost::<u32>().unwrap().max(cosmos_runtime::resource_entry_control_cost::<u32>().unwrap());
    std::println!("RBF08L_HOST std_split/split/run/held_round/static={e:?} runtime={runtime} E={}",e[4]+u128::from(runtime));
}
