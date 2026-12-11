//! 同一最终Frozen与可信规范来源的完整精确迁移检查。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken,Error,ErrorCode};
use cosmos_memory::Frozen;
use cosmos_runtime::BudgetedBuffer;
use crate::{RationalRef,natural_from_canonical_limbs,compare_natural,common::observe};
use super::CheckedPacked;
use super::super::pack::packed_layout;

/// 只在实际目标两规范幅值均与source精确相等后绑定同一owner及源符号。
/// 每个失败返回完整原Frozen；取消/Error原样保持，内部布局或不等为无上下文IIV。
/// 不重跑高层规范化，不接受生产者bool/tag；O(N)时间/O(1)额外控制。
/// N为有效字数，目标借用均在owner移入Checked前结束，无共享可写状态。
pub(in crate::rational::owning) fn check_packed<'l>(source:&RationalRef<'_,'_>,candidate:BudgetedBuffer<'l,u32,Frozen>,
    cancel:CancellationToken<'_>)->core::result::Result<CheckedPacked<'l>,(Error,BudgetedBuffer<'l,u32,Frozen>)> {
    let r=observe(cancel); let ()=match r {Ok(m)=>m,Err(e)=>return Err((e,candidate))};
    let r=packed_layout(source); let planned=match r {Ok(m)=>m,Err(e)=>return Err((e,candidate))};
    let (layout,n_used,d_used)=planned; let layout_ref=&layout; let total=layout_ref.capacity();
    let slice_ref=&candidate; let actual=slice_ref.as_slice(); let len=actual.len();
    let capacity_ref=&candidate; let capacity=capacity_ref.capacity(); let bad_len=len!=total; let bad_capacity=capacity!=total;
    if bad_len||bad_capacity {return Err((Error::new(ErrorCode::InternalInvariantViolation),candidate));}
    let r=actual.split_at_checked(n_used); let parts=match r {Some(m)=>m,None=>return Err((Error::new(ErrorCode::InternalInvariantViolation),candidate))};
    let (n,d)=parts; let d_len=d.len(); let empty=d_len==0;
    if empty {return Err((Error::new(ErrorCode::InternalInvariantViolation),candidate));}
    let r=natural_from_canonical_limbs(n,cancel); let numerator=match r {Ok(m)=>m,Err(e)=>return Err((e,candidate))};
    let r=natural_from_canonical_limbs(d,cancel); let denominator=match r {Ok(m)=>m,Err(e)=>return Err((e,candidate))};
    let nr=&numerator; let dr=&denominator; let integer=source.numerator(); let sn=integer.magnitude(); let sd=source.denominator();
    let r=compare_natural(nr,sn,cancel); let n_order=match r {Ok(m)=>m,Err(e)=>return Err((e,candidate))};
    match n_order {Ordering::Equal=>(),Ordering::Less|Ordering::Greater=>return Err((Error::new(ErrorCode::InternalInvariantViolation),candidate))}
    let r=compare_natural(dr,sd,cancel); let d_order=match r {Ok(m)=>m,Err(e)=>return Err((e,candidate))};
    match d_order {Ordering::Equal=>(),Ordering::Less|Ordering::Greater=>return Err((Error::new(ErrorCode::InternalInvariantViolation),candidate))}
    let sign=integer.sign();
    let checked=CheckedPacked {owner:candidate,sign,numerator_used:n_used,denominator_used:d_used}; Ok(checked)
}
