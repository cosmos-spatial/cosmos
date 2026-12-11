//! 有限数学/资源行为：完整创建、三个峰值、独立读取和真实算术接线。
use cosmos_foundation::{CancellationState,ErrorCode};
use cosmos_runtime::LedgerState;
use crate::{IntegerSign as G,SquareClassification as SC};
use super::{publish::{publish_host,publish_after_prepare_cancel_host},read::{read_host,read_clone_cancel_host,read_after_run_cancel_host},consume::consume_read_host,integration::integration_host,cost};
pub(super) fn created(n:&[u32],ns:G,d:&[u32],ds:G)->super::super::Rational {
    let state=CancellationState::new();let (result,_)=publish_host(n,ns,d,ds,&state,0).unwrap();result.unwrap()
}
#[test]
fn signed_zero_non_unit_and_large_factor_create_read_and_exact_peaks() {
    let large_n=[0,0,1];let large_d=[0,1];
    let cases:[(&[u32],G,&[u32],G,&[u32],G,&[u32]);5]=[
        (&[6],G::Positive,&[15],G::Positive,&[2],G::Positive,&[5]),
        (&[2],G::Negative,&[8],G::Negative,&[1],G::Positive,&[4]),
        (&[2],G::Positive,&[8],G::Negative,&[1],G::Negative,&[4]),
        (&[],G::Zero,&[7],G::Negative,&[],G::Zero,&[1]),
        (&large_n,G::Positive,&large_d,G::Positive,&[0,1],G::Positive,&[1]),
    ];
    for (n,ns,d,ds,en,es,ed) in cases {
        // 独立堆数组保证两个完整参考范围不交，不依赖常量池是否合并尾段。
        let expected_n=en.to_vec();let expected_d=ed.to_vec();let en=expected_n.as_slice();let ed=expected_d.as_slice();
        let state=CancellationState::new();let (result,snapshot)=publish_host(n,ns,d,ds,&state,0).unwrap();let value=result.unwrap();
        let payload=value.owner.payload_allocation_bytes();let control=value.owner.control_allocation_bytes();
        let expected_payload=((en.len()+ed.len())*core::mem::size_of::<u32>()) as u64;
        assert_eq!(payload,expected_payload);assert_eq!(value.owner.len(),en.len()+ed.len());assert_eq!(value.owner.capacity(),en.len()+ed.len());
        assert_eq!(&value.owner.as_slice()[..en.len()],en);assert_eq!(&value.owner.as_slice()[en.len()..],ed);
        let bits=|x:&[u32]|->u64 {if x.is_empty(){1}else{((x.len()-1)*32+32-x[x.len()-1].leading_zeros() as usize) as u64}};
        let nb=bits(n);let db=bits(d);let k=nb.max(db);let do_bytes=4*(nb.div_ceil(32)+db.div_ceil(32));let ds_bytes=4*(k.div_ceil(32)+3*(k+1).div_ceil(32));
        let dynamic=(do_bytes+ds_bytes).max(do_bytes+payload).max(payload+control);let bound=(do_bytes+ds_bytes).max(2*do_bytes).max(do_bytes+control);
        let b=((n.len()+d.len())*4+core::mem::size_of::<CancellationState>()) as u64;let e=cost::creation_control_cost().unwrap();
        assert_eq!(snapshot.state,LedgerState::ClosedWithResult);assert_eq!(snapshot.borrowed,b);assert_eq!(snapshot.exit,e);assert_eq!(snapshot.used,e+payload+control);assert_eq!(snapshot.pending,0);
        assert_eq!(snapshot.high_water,b+e+dynamic);assert_eq!(snapshot.limit,b+e+bound);assert_eq!(snapshot.reserved,snapshot.limit);
        let read_state=CancellationState::new();let (r,read)=read_host(&value,en,es,ed,&read_state,0).unwrap();r.unwrap();
        let rb=(core::mem::size_of::<super::super::Rational>()+core::mem::size_of::<CancellationState>()+(en.len()+ed.len())*4) as u64+payload+control;
        assert_eq!(read.borrowed,rb);assert_eq!(read.exit,cost::read_control_cost().unwrap());assert_eq!(read.high_water,rb+read.exit);assert_eq!(read.used,read.exit);assert_eq!(read.pending,0);assert_eq!(read.state,LedgerState::Sealed);
        let consume_state=CancellationState::new();let (r,consumed)=consume_read_host(value,en,es,ed,&consume_state,0).unwrap();r.unwrap();assert_eq!(consumed.borrowed,rb-core::mem::size_of::<super::super::Rational>() as u64);assert_eq!(consumed.high_water,consumed.borrowed+consumed.exit);
        std::println!("RBF08N create B={b} E={e} Do={do_bytes} Ds={ds_bytes} Dp={payload} Dc={control} bound={bound} actual={dynamic} high={}; read B={rb} E={} D=0",snapshot.high_water,read.exit);
    }
}
#[test]
fn creation_errors_budget_cancel_and_late_error_priority() {
    let state=CancellationState::new();let zero=publish_host(&[],G::Zero,&[],G::Zero,&state,0);assert_eq!(zero.err().unwrap().code,ErrorCode::InternalInvariantViolation);
    let state=CancellationState::new();let (result,s)=publish_after_prepare_cancel_host(&[6],G::Positive,&[15],G::Positive,&state,0).unwrap();assert_eq!(result.err().unwrap().code,ErrorCode::Cancelled);assert_eq!(s.state,LedgerState::Sealed);assert_eq!(s.used,s.exit);assert_eq!(s.pending,0);
    // R恰好允许建账但不允许首个out：减少完整动态界，不能误称pack/control注入。
    let state=CancellationState::new();let successful=publish_host(&[6],G::Positive,&[15],G::Positive,&state,0).unwrap();let dynamic=successful.1.limit-successful.1.borrowed-successful.1.exit;drop(successful.0);
    let state=CancellationState::new();let (r,s)=publish_host(&[6],G::Positive,&[15],G::Positive,&state,dynamic).unwrap();assert_eq!(r.err().unwrap().code,ErrorCode::BudgetExceeded);assert_eq!(s.used,s.exit);assert_eq!(s.state,LedgerState::Sealed);
    let state=CancellationState::new();let (r,s)=publish_after_prepare_cancel_host(&[6],G::Positive,&[15],G::Positive,&state,dynamic).unwrap();assert_eq!(r.err().unwrap().code,ErrorCode::BudgetExceeded);assert_eq!(s.used,s.exit);
    let state=CancellationState::new();assert_eq!(publish_host(&[6],G::Positive,&[15],G::Positive,&state,u64::MAX).err().unwrap().code,ErrorCode::RepresentationCapacityExceeded);
    let state=CancellationState::new();state.request_cancel();assert_eq!(publish_host(&[6],G::Positive,&[15],G::Positive,&state,0).err().unwrap().code,ErrorCode::Cancelled);
}
#[test]
fn read_cancellation_error_priority_shortfall_and_original_survives() {
    let value=created(&[6],G::Positive,&[15],G::Positive);let state=CancellationState::new();let (r,s)=read_clone_cancel_host(&value,&[2],G::Positive,&[5],&state,0).unwrap();assert_eq!(r.unwrap_err().code,ErrorCode::Cancelled);assert_eq!(s.state,LedgerState::Sealed);assert_eq!(s.used,s.exit);
    let state=CancellationState::new();let (r,_)=read_host(&value,&[2],G::Positive,&[5],&state,0).unwrap();r.unwrap();
    let state=CancellationState::new();let (r,_)=read_after_run_cancel_host(&value,&[2],G::Positive,&[5],&state,0).unwrap();assert_eq!(r.unwrap_err().code,ErrorCode::Cancelled);
    let state=CancellationState::new();let (r,_)=read_after_run_cancel_host(&value,&[3],G::Positive,&[5],&state,0).unwrap();let error=r.unwrap_err();assert_eq!(error.code,ErrorCode::InternalInvariantViolation);assert_eq!(error.stage,None);assert_eq!(error.input_index,None);
    let state=CancellationState::new();assert_eq!(read_host(&value,&[2],G::Positive,&[5],&state,1).unwrap_err().code,ErrorCode::BudgetExceeded);
    let state=CancellationState::new();state.request_cancel();assert_eq!(read_host(&value,&[2],G::Positive,&[5],&state,0).unwrap_err().code,ErrorCode::Cancelled);
}
#[test]
fn owned_ref_enters_real_comparison_and_square_with_serial_workspaces() {
    for (n,ns,d,expected) in [(8,G::Positive,18,SC::Square),(6,G::Positive,15,SC::NonSquare),(8,G::Negative,18,SC::NonSquare),(0,G::Zero,7,SC::Square)] {
        let na=[n];let empty=[];let input=if n==0 {&empty[..]}else{&na[..]};let da=[d];let value=created(input,ns,&da,G::Positive);
        let state=CancellationState::new();let (r,s)=integration_host(&value,&state,0).unwrap();let (order,class)=r.unwrap();assert_eq!(order,core::cmp::Ordering::Equal);match (class,expected) {(SC::Square,SC::Square)|(SC::NonSquare,SC::NonSquare)=>(),_=>panic!("独立分类不符")};assert_eq!(s.state,LedgerState::Sealed);assert_eq!(s.used,s.exit);assert_eq!(s.pending,0);
        assert_eq!(s.exit,cost::integration_control_cost().unwrap());let b=core::mem::size_of::<super::super::Rational>() as u64+value.owner.payload_allocation_bytes()+value.owner.control_allocation_bytes()+core::mem::size_of::<CancellationState>() as u64;assert_eq!(s.borrowed,b);assert_eq!(s.high_water,s.limit);
        let dynamic=s.limit-s.borrowed-s.exit;let state=CancellationState::new();let (r,failed)=integration_host(&value,&state,dynamic).unwrap();assert_eq!(r.err().unwrap().code,ErrorCode::BudgetExceeded);assert_eq!(failed.high_water,failed.borrowed+failed.exit);assert_eq!(failed.state,LedgerState::Sealed);
        let state=CancellationState::new();state.request_cancel();assert_eq!(integration_host(&value,&state,0).err().unwrap().code,ErrorCode::Cancelled);
        std::println!("RBF08N integrate B={} E={} D=max(workspaces)={} high={}",s.borrowed,s.exit,dynamic,s.high_water);
    }
}
