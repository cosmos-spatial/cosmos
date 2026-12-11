//! 真实堆输入先结束，Prepared再发布；原handle先释放后clone仍可读。
use cosmos_foundation::{CancellationState,ErrorCode};
use cosmos_runtime::{ResourceLedger,LedgerState};
use crate::{IntegerSign as G,natural_from_canonical_limbs,integer_from_parts,prepare_rational_result};
use super::{plan::{publish_borrowed,publish_plan},finish::finish_prepared,read::read_host,consume::consume_read_host,cost};
#[test]
fn heap_inputs_then_creator_ledger_token_end_before_owned_reads_and_last_clone_drop() {
    let (value,creation)={
        let state=CancellationState::new();let ledger;
        let prepared={
            let n=std::vec![6_u32];let d=std::vec![15_u32];let token=state.token();
            let nv=natural_from_canonical_limbs(&n,token).unwrap();let dv=natural_from_canonical_limbs(&d,token).unwrap();
            let nv=integer_from_parts(G::Positive,nv,token).unwrap();let dv=integer_from_parts(G::Positive,dv,token).unwrap();
            let b=publish_borrowed(&n,&d).unwrap();let (b,e,r,l)=publish_plan(&nv,&dv,b,0).unwrap();ledger=ResourceLedger::new(b,e,r,l).unwrap();
            prepare_rational_result(&nv,&dv,&ledger,token).unwrap()
        };
        let (result,s)=finish_prepared(Ok(prepared),&ledger,state.token()).unwrap();let value=result.unwrap();assert_eq!(s.state,LedgerState::ClosedWithResult);(value,s)
    };
    let state=CancellationState::new();let (r,_)=read_host(&value,&[2],G::Positive,&[5],&state,0).unwrap();r.unwrap();
    let clone=value.try_clone().unwrap();drop(value);let state=CancellationState::new();let (r,_)=consume_read_host(clone,&[2],G::Positive,&[5],&state,0).unwrap();r.unwrap();
    assert_eq!(creation.state,LedgerState::ClosedWithResult);assert_eq!(creation.used,creation.exit+8+cosmos_memory::SharedControlLayout::<u32>::for_type().unwrap().allocation_bytes());
}
#[test]
fn direct_pre_cancel_has_priority_over_insufficient_dynamic_budget_and_alias_is_supported() {
    let raw=[6];let state=CancellationState::new();let token=state.token();let n=natural_from_canonical_limbs(&raw,token).unwrap();let n=integer_from_parts(G::Positive,n,token).unwrap();
    let b=(core::mem::size_of::<crate::IntegerRef<'_>>()+4+core::mem::size_of::<CancellationState>()) as u64;let e=cost::creation_control_cost().unwrap();let ledger=ResourceLedger::new(b,e,b+e,b+e).unwrap();let before=ledger.snapshot();state.request_cancel();
    let result=prepare_rational_result(&n,&n,&ledger,token);assert_eq!(result.err().unwrap().code,ErrorCode::Cancelled);assert_eq!(ledger.snapshot(),before);ledger.seal().unwrap();
    let state=CancellationState::new();let token=state.token();let ledger=ResourceLedger::new(b,e,b+e+1024,b+e+1024).unwrap();
    // 同一整数对象与同一幅值片只计一次，地址仅核资源范围，不参与数值认证。
    let left=&n;let right=&n;assert!(core::ptr::eq(left,right));let prepared=prepare_rational_result(left,right,&ledger,token).unwrap();drop(n);
    let (r,_)=finish_prepared(Ok(prepared),&ledger,token).unwrap();let value=r.unwrap();let view=value.as_ref(token).unwrap();assert_eq!(view.numerator().magnitude().limbs(),[1]);assert_eq!(view.denominator().limbs(),[1]);
}
