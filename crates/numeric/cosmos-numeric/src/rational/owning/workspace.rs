//! 两真实布局与scratch独立释放；规范化返回仅借Qn/Qd。
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result, checked::{checked_add, checked_usize_to_u64}};
use cosmos_memory::{BufferLayout, Building};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger};
use crate::{IntegerRef, NaturalCapacity, RationalRef, common::observe, normalize_rational,
    rational_workspace::split_rational_workspace};

/// 四容量受检转u64，out=Qn+Qd、scratch=G+3S；错误原样或表示容量错误。
/// O(1)时间/空间，无申请/写入；布局不借容量，所有和在工厂前检查。
pub(super) fn normalization_layouts(qn:&NaturalCapacity, qd:&NaturalCapacity,
    gcd:&NaturalCapacity, scratch:&NaturalCapacity) -> Result<(BufferLayout<u32>,BufferLayout<u32>)> {
    let a=qn.limb_capacity(); let b=qd.limb_capacity(); let c=gcd.limb_capacity(); let d=scratch.limb_capacity();
    let r=checked_usize_to_u64(a); let a=match r {Some(m)=>m,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let r=checked_usize_to_u64(b); let b=match r {Some(m)=>m,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let r=checked_usize_to_u64(c); let c=match r {Some(m)=>m,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let r=checked_usize_to_u64(d); let d=match r {Some(m)=>m,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let r=checked_add(a,b); let out=match r {Some(m)=>m,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let r=checked_add(c,d); let s=match r {Some(m)=>m,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let r=checked_add(s,d); let s=match r {Some(m)=>m,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let r=checked_add(s,d); let s=match r {Some(m)=>m,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let r=BufferLayout::for_capacity(out); let out=match r {Ok(m)=>m,Err(e)=>return Err(e)};
    let r=BufferLayout::for_capacity(s); let scratch=match r {Ok(m)=>m,Err(e)=>return Err(e)};
    let pair=(out,scratch); Ok(pair)
}

/// 入口取消后取得同ledger的scratch，完整MAX初始化、受检四分并调用规范化。
/// 成功只借两个输出；先结束scratch Loan再实际释放owner，失败同样自动释放。
/// K为最大输入位数，保守O(K³)时间/O(K)位scratch，无共享写或额外申请。
pub(super) fn normalize_in_workspace<'n,'d>(numerator:&IntegerRef<'_>,denominator:&IntegerRef<'_>,
    qn:&'n mut[u32], qd:&'d mut[u32], qnc:&NaturalCapacity,qdc:&NaturalCapacity,
    gc:&NaturalCapacity,sc:&NaturalCapacity,layout:BufferLayout<u32>,ledger:&ResourceLedger,
    cancel:CancellationToken<'_>) -> Result<RationalRef<'n,'d>> {
    let r=observe(cancel); let ()=match r {Ok(m)=>m,Err(e)=>return Err(e)};
    let layout_ref=&layout; let count=layout_ref.capacity();
    let r=BudgetedBuffer::<u32,Building>::try_allocate(ledger,layout); let mut owner=match r {Ok(m)=>m,Err(e)=>return Err(e)};
    let owner_ref=&mut owner; let mut loan=owner_ref.loan();
    let loan_ref=&mut loan; let r=loan_ref.fill_to(count,u32::MAX,cancel); let ()=match r {Ok(m)=>m,Err(e)=>return Err(e)};
    let loan_ref=&mut loan; let packed=loan_ref.as_mut_slice();
    let r=split_rational_workspace(&mut *packed,gc,sc); let parts=match r {Ok(m)=>m,Err(e)=>return Err(e)};
    let (g,x,y,z)=parts;
    let n_work=&mut *qn; let d_work=&mut *qd; let g_work=&mut *g; let x_work=&mut *x; let y_work=&mut *y; let z_work=&mut *z;
    let r=normalize_rational(numerator,denominator,n_work,d_work,g_work,x_work,y_work,z_work,qnc,qdc,gc,sc,cancel);
    let value=match r {Ok(m)=>m,Err(e)=>return Err(e)};
    drop(loan); drop(owner); Ok(value)
}
