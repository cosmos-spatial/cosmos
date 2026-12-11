//! 单独固定来源准备后的局部预算、取消、恢复与最终数值迁移拒绝。
use cosmos_foundation::{CancellationState,CancellationToken,ErrorCode};
use cosmos_memory::{BufferLayout,Building};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger,LedgerState};
use crate::{IntegerSign as G,RationalRef,natural_from_canonical_limbs,integer_from_parts,rational_normalization_capacity,normalize_rational};
use super::{budget::{pack_budget_host,control_budget_host},cancel::{check_cancel_host,control_cancel_host},freeze_recovery::freeze_recovery_host,copy_cancel::copy_cancel_host,cost,super::check_packed};

/// 驱动先准备独立规范来源，容量限定为本文件两个固定夹具；scratch均在返回前结束。
/// 返回仅借两个out；完整retained由调用方在可变借出前记录，局部阶段另建账。
fn source<'n,'d>(n:&[u32],d:&[u32],nout:&'n mut[u32],dout:&'d mut[u32])->RationalRef<'n,'d> {
    let token=CancellationToken::empty();let n=natural_from_canonical_limbs(n,token).unwrap();let d=natural_from_canonical_limbs(d,token).unwrap();
    let n=integer_from_parts(G::Positive,n,token).unwrap();let d=integer_from_parts(G::Positive,d,token).unwrap();let (nc,dc,gc,sc)=rational_normalization_capacity(&n,&d).unwrap();
    assert!(gc.limb_capacity()<=257&&sc.limb_capacity()<=257);let mut g=[u32::MAX;257];let mut x=[u32::MAX;257];let mut y=[u32::MAX;257];let mut z=[u32::MAX;257];
    normalize_rational(&n,&d,nout,dout,&mut g,&mut x,&mut y,&mut z,&nc,&dc,&gc,&sc,token).unwrap()
}
#[test]
fn exact_pack_control_budget_and_complete_cancel_freeze_recovery() {
    let mut nout=[u32::MAX];let mut dout=[u32::MAX];let retained=(nout.len(),dout.len());let value=source(&[6],&[15],&mut nout,&mut dout);assert_eq!((value.numerator().magnitude().limbs().len(),value.denominator().limbs().len()),retained);
    for (run,expected,live) in [
        (pack_budget_host as fn(&RationalRef<'_,'_>,&CancellationState)->_,ErrorCode::BudgetExceeded,0),
        (control_budget_host,ErrorCode::BudgetExceeded,8),
        (check_cancel_host,ErrorCode::Cancelled,8),
        (control_cancel_host,ErrorCode::Cancelled,8),
        (freeze_recovery_host,ErrorCode::InternalInvariantViolation,8),
    ] {
        let state=CancellationState::new();let (result,before,clean,sealed)=run(&value,&state).unwrap();let error=result.unwrap_err();assert_eq!(error.code,expected);assert_eq!(error.stage,None);assert_eq!(error.input_index,None);
        assert_eq!(before.state,LedgerState::Open);assert_eq!(before.used,before.exit+live);assert_eq!(before.pending,0);assert_eq!(clean.used,clean.exit);assert_eq!(clean.pending,0);assert_eq!(sealed.state,LedgerState::Sealed);assert_eq!(sealed.used,sealed.exit);assert_eq!(sealed.high_water,clean.high_water);
        assert_eq!(before.borrowed,(core::mem::size_of::<RationalRef<'_,'_>>()+8+core::mem::size_of::<CancellationState>()) as u64);
        std::println!("RBF08N stage {:?} B={} E={} gateU={} cleanU={} P={} H={}",expected,before.borrowed,before.exit,before.used,clean.used,sealed.pending,sealed.high_water);
    }
}
#[test]
fn copy_after_256_words_cancel_preserves_next_length_and_complete_prefix() {
    let mut raw=[0;257];raw[0]=1;raw[256]=1;let mut nout=[u32::MAX;257];let mut dout=[u32::MAX];let retained=(nout.len(),dout.len());
    let value=source(&raw,&[1],&mut nout,&mut dout);assert_eq!((value.numerator().magnitude().limbs().len(),value.denominator().limbs().len()),retained);
    let state=CancellationState::new();let (r,progress,before,clean,sealed)=copy_cancel_host(&value,&state).unwrap();assert_eq!(r.unwrap_err().code,ErrorCode::Cancelled);
    let (a,b,verified)=progress.expect("目标复制接缝必须已到达");assert_eq!((a,b),(256,256));verified.unwrap();
    assert_eq!(before.used,before.exit+1032);assert_eq!(before.high_water,before.borrowed+before.exit+1032);assert_eq!(before.pending,0);assert_eq!(clean.used,clean.exit);assert_eq!(sealed.state,LedgerState::Sealed);
    std::println!("RBF08N copy B={} E={} fullD=1032 gateU={} cleanU={} H={}",before.borrowed,before.exit,before.used,clean.used,sealed.high_water);
}
#[test]
fn same_final_frozen_must_equal_source_and_every_rejection_returns_that_owner() {
    let mut nout=[u32::MAX];let mut dout=[u32::MAX];let value=source(&[6],&[15],&mut nout,&mut dout);
    for payload in [&[2,15][..],&[3,5][..],&[2,5,1][..]] {
        let e=cost::creation_control_cost().unwrap();let b=(core::mem::size_of::<RationalRef<'_,'_>>()+8+core::mem::size_of::<CancellationState>()) as u64;let d=(payload.len()*4) as u64;let ledger=ResourceLedger::new(b,e,b+e+d,b+e+d).unwrap();
        let layout=BufferLayout::<u32>::for_capacity(payload.len() as u64).unwrap();let mut building=BudgetedBuffer::<u32,Building>::try_allocate(&ledger,layout).unwrap();{
            let mut loan=building.loan();for &word in payload {loan.append(word).unwrap();}
        }
        let frozen=match building.freeze(payload.len()){Ok(v)=>v,Err(_)=>panic!("准备freeze失败")};let ptr=frozen.as_slice().as_ptr();let before=ledger.snapshot();
        let attempt=check_packed(&value,frozen,CancellationToken::empty());let (error,returned)=match attempt {Err(pair)=>pair,Ok(_)=>panic!("错误最终载荷被接受")};
        assert_eq!(error.code,ErrorCode::InternalInvariantViolation);assert_eq!(error.stage,None);assert_eq!(error.input_index,None);assert_eq!(returned.as_slice(),payload);assert_eq!(returned.as_slice().as_ptr(),ptr);assert_eq!(ledger.snapshot(),before);
        drop(returned);assert_eq!(ledger.snapshot().used,e);ledger.seal().unwrap();
    }
}
