//! 固定真实规范输入、retained绑定、完整单owner峰值和必要取消接缝。
mod host;
mod run;
mod split;
mod finish;
mod phases;
mod phase_host;
mod cost;
mod reference;
mod phase_cost;
mod phase_reference;
use cosmos_foundation::{CancellationState,ErrorCode};
use cosmos_runtime::{LedgerSnapshot,LedgerState};
use crate::{IntegerSign,RationalRef};
use super::behavior::{normalized,is_square,error};
use host::square_round_trip;
use phase_host::{fill_round_trip,between_round_trip,late_round_trip};
fn snapshot(s:&LedgerSnapshot,retained:usize,d:u64,peak:u64) {
    let runtime=cosmos_runtime::two_buffer_control_cost::<u32>().unwrap().max(cosmos_runtime::resource_entry_control_cost::<u32>().unwrap());
    let b=(retained*core::mem::size_of::<u32>()+core::mem::size_of::<RationalRef<'_,'_>>()+core::mem::size_of::<CancellationState>()) as u64;
    assert_eq!(s.state,LedgerState::Sealed);assert_eq!(s.pending,0);assert_eq!(s.used,s.exit);
    assert_eq!(u128::from(s.exit),reference::model().all+u128::from(runtime));
    assert_eq!(s.borrowed,b);assert_eq!(s.limit,b+s.exit+d);assert_eq!(s.high_water,b+s.exit+peak);
}
#[test]
fn actual_backing_retained_before_normalization_and_full_owner_lifetime() {
    for (n,sign,d,expected) in [(&[9][..],IntegerSign::Positive,&[4][..],true),(&[][..],IntegerSign::Zero,&[7][..],true)] {
        let mut qn=[u32::MAX;4];let mut qd=[u32::MAX;2];
        let (nr,dr)=(qn.len(),qd.len());
        let input=normalized(n,sign,d,IntegerSign::Positive,&mut qn,&mut qd);
        let state=CancellationState::new();let out=square_round_trip(&input,nr,dr,&state,0).unwrap();
        snapshot(&out.1,nr+dr,12,12);assert_eq!(out.1.reserved,out.1.limit);assert_eq!(is_square(out.0),expected);
        std::println!("RBF08M_RESOURCE {:?}",out.1);
    }
}
#[test]
fn exact_budget_shortfalls_and_outer_checked_failure() {
    for short in [1_u64,12,13,u64::MAX] {
        let mut qn=[0];let mut qd=[0];let (nr,dr)=(qn.len(),qd.len());
        let input=normalized(&[9],IntegerSign::Positive,&[4],IntegerSign::Positive,&mut qn,&mut qd);
        let state=CancellationState::new();let attempted=square_round_trip(&input,nr,dr,&state,short);
        if short<=12 {
            let out=attempted.unwrap();snapshot(&out.1,nr+dr,12,0);assert_eq!(out.1.reserved,out.1.limit-short);
            error(out.0,ErrorCode::BudgetExceeded);std::println!("RBF08M_BUDGET short={short} {:?}",out.1);
        } else {error(attempted,if short==13 {ErrorCode::BudgetExceeded}else{ErrorCode::RepresentationCapacityExceeded});}
    }
    let mut qn=[0];let mut qd=[0];let (nr,dr)=(qn.len(),qd.len());
    let input=normalized(&[9],IntegerSign::Positive,&[4],IntegerSign::Positive,&mut qn,&mut qd);
    let state=CancellationState::new();state.request_cancel();
    error(square_round_trip(&input,nr,dr,&state,0),ErrorCode::Cancelled);
}
#[test]
fn fill_256_to_258_and_between_helpers_cancel_retain_full_d_until_release() {
    let mut denominator=[0_u32;171];denominator[170]=1;
    let mut qn=[0];let mut qd=[0;171];let (nr,dr)=(qn.len(),qd.len());
    let input=normalized(&[1],IntegerSign::Positive,&denominator,IntegerSign::Positive,&mut qn,&mut qd);
    let state=CancellationState::new();let out=fill_round_trip(&input,nr,dr,&state,0).unwrap();
    snapshot(&out.1,nr+dr,1032,1032);error(out.0,ErrorCode::Cancelled);
    std::println!("RBF08M_FILL D=1032 initialized_prefix=256 capacity=258 {:?}",out.1);
    let mut qn=[0];let mut qd=[0];let (nr,dr)=(qn.len(),qd.len());
    let input=normalized(&[1],IntegerSign::Positive,&[2],IntegerSign::Positive,&mut qn,&mut qd);
    let state=CancellationState::new();let out=between_round_trip(&input,nr,dr,&state,0).unwrap();
    snapshot(&out.1,nr+dr,12,12);error(out.0,ErrorCode::Cancelled);
    std::println!("RBF08M_BETWEEN {:?}",out.1);
}
#[test]
fn late_cancel_square_nonsquare_and_prior_business_error_are_distinguished() {
    for (n,short) in [(9_u32,0_u64),(2,0),(9,1)] {
        let mut qn=[0];let mut qd=[0];let (nr,dr)=(qn.len(),qd.len());
        let input=normalized(&[n],IntegerSign::Positive,&[4],IntegerSign::Positive,&mut qn,&mut qd);
        let state=CancellationState::new();let out=late_round_trip(&input,nr,dr,&state,short).unwrap();
        snapshot(&out.1,nr+dr,12,if short==0 {12}else{0});
        error(out.0,if short==0 {ErrorCode::Cancelled}else{ErrorCode::BudgetExceeded});
    }
}
#[test]
fn complete_host_fees_thirteen_sources_and_all_children_are_strict() {
    let e=reference::model();let l=cost::inputs();let loan=l.loan.as_ref().unwrap();
    let sources=[l.error,l.observe,l.len,l.numeric,l.square,l.to_u64,l.binary,l.layout_new,l.layout_cap,l.layout_bytes,l.query03b,l.request];
    for (a,b) in sources.into_iter().zip(e.sources) {assert_eq!(a.map(u128::from),Some(b));}
    assert_eq!([loan.len,loan.capacity,loan.slice,loan.append,loan.truncate,loan.mut_slice,loan.fill],e.loan);
    for (a,b) in [cost::std_split(&[]),cost::split(&[]),cost::run(&[]),cost::finish(&[]),cost::round(&[])].into_iter().zip(e.held) {
        assert_eq!(a.map(u128::from),Some(b));
    }
    for (a,b) in cost::parents(&l).into_iter().zip(e.parents) {assert_eq!(a.map(u128::from),Some(b));}
    const C:Option<u64>=cost::static_control();assert_eq!(C.map(u128::from),Some(e.all));
    for (a,b) in phase_cost::request_parents().into_iter().zip(phase_reference::request()) {assert_eq!(a.map(u128::from),Some(b));}
    let phases=phase_reference::model(&e.sources,loan,cost::split_cost(&l).unwrap() as u128);
    assert_eq!(phase_cost::fill(&[]).map(u128::from),Some(phases[0]));assert_eq!(phase_cost::between(&[]).map(u128::from),Some(phases[1]));
    for i in 0..13 {
        let mut l=cost::inputs();match i {0=>l.error=None,1=>l.observe=None,2=>l.len=None,3=>l.numeric=None,4=>l.square=None,5=>l.loan=None,
            6=>l.to_u64=None,7=>l.binary=None,8=>l.layout_new=None,9=>l.layout_cap=None,10=>l.layout_bytes=None,11=>l.query03b=None,12=>l.request=None,_=>unreachable!()}
        assert_eq!(cost::compute(&l),None);
    }
    for (f,n) in [(cost::split as fn(&[Option<u64>])->Option<u64>,4),(cost::run,7),(cost::finish,1),(phase_cost::fill,5),(phase_cost::between,9),(cost::round,13),(cost::round,14)] {
        for i in 0..n {let mut c=std::vec![Some(100000);n];c[i]=None;assert_eq!(f(&c),None);}
        let h=f(&[]).unwrap();assert_eq!(f(&[Some(u64::MAX-h)]),Some(u64::MAX));assert_eq!(f(&[Some(u64::MAX-h+1)]),None);
    }
    let runtime=cosmos_runtime::two_buffer_control_cost::<u32>().unwrap().max(cosmos_runtime::resource_entry_control_cost::<u32>().unwrap());
    std::println!("RBF08M_HOST held={:?} parents={:?} request={:?} Loan={:?} C={} runtime={} E={}",e.held,e.parents,phase_reference::request(),e.loan,e.all,runtime,e.all+u128::from(runtime));
}
