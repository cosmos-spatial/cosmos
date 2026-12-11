//! 两有效幅值分段复制，检查同一最终Frozen；不具备状态字段构造权限。
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result,checked::{checked_add,checked_usize_to_u64}};
use cosmos_memory::{BufferLayout,Building,LoanBuffer};
use cosmos_runtime::{BudgetedBuffer,ResourceLedger};
use crate::{RationalRef,common::{observe,read_u32}};
use super::sealed::{CheckedPacked,check_packed};

/// 从可信来源两有效长度受检规划精确连续布局，不签发数值资格。
/// O(1)时间/空间，无申请/写入；usize→u64及总和溢出均拒绝。
pub(super) fn packed_layout(source:&RationalRef<'_,'_>)->Result<(BufferLayout<u32>,usize,usize)> {
    let integer=source.numerator(); let n=integer.magnitude(); let d=source.denominator();
    let ns=n.limbs(); let ds=d.limbs(); let nu=ns.len(); let du=ds.len();
    let r=checked_usize_to_u64(nu); let n64=match r {Some(m)=>m,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let r=checked_usize_to_u64(du); let d64=match r {Some(m)=>m,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let r=checked_add(n64,d64); let total=match r {Some(m)=>m,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
    let r=BufferLayout::for_capacity(total); let layout=match r {Ok(m)=>m,Err(e)=>return Err(e)};
    let assembled=(layout,nu,du); Ok(assembled)
}
/// 每步先取消、最多复制256字，append成功后才推进next；空段仍观察取消。
/// next≤source.len，错误无后继读取，部分初始化事实由同一Loan维护。
/// O(min(剩余字数,256))时间/O(1)空间，无申请或共享可写状态。
pub(super) fn append_part_step(source:&[u32],target:&mut LoanBuffer<'_,u32>,next:&mut usize,
    cancel:CancellationToken<'_>)->Result<bool> {
    let r=observe(cancel); let ()=match r {Ok(m)=>m,Err(e)=>return Err(e)};
    let n=source.len(); let start=*next; let bad_start=start>n;
    if bad_start {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    let remaining=n-start; let large=remaining>256; let count=if large {256}else{remaining};
    let end=start+count;
    loop {
        let more=*next<end; if !more {break;}
        let index=*next; let r=read_u32(source,index); let word=match r {Ok(m)=>m,Err(e)=>return Err(e)};
        let target_ref=&mut *target; let r=target_ref.append(word); let ()=match r {Ok(m)=>m,Err(e)=>return Err(e)};
        let advance=index+1; *next=advance;
    }
    let finished=*next==n; Ok(finished)
}
/// 完整复制一段，直到步进完成；Err保持实际部分前缀并终止。
/// O(source.len)时间/O(1)控制，不额外分配，借用仅在调用内。
pub(super) fn append_part(source:&[u32],target:&mut LoanBuffer<'_,u32>,cancel:CancellationToken<'_>)->Result<()> {
    let mut next=0; loop {
        let target_ref=&mut *target; let next_ref=&mut next;
        let r=append_part_step(source,target_ref,next_ref,cancel); let done=match r {Ok(m)=>m,Err(e)=>return Err(e)};
        if done {return Ok(());}
    }
}
/// 来源保持活跃时取得新载荷、复制两有效段、冻结并完整检查同一块。
/// freeze/check失败消费完整恢复owner再原样返回错误；成功不借source。
/// N为总有效字数，O(N)复制及检查时间、O(N)新增载荷；无共享可写状态。
pub(super) fn pack_and_check<'l>(source:&RationalRef<'_,'_>,ledger:&'l ResourceLedger,
    cancel:CancellationToken<'_>)->Result<CheckedPacked<'l>> {
    let r=observe(cancel); let ()=match r {Ok(m)=>m,Err(e)=>return Err(e)};
    let r=packed_layout(source); let planned=match r {Ok(m)=>m,Err(e)=>return Err(e)};
    let (layout,_n_used,_d_used)=planned; let layout_ref=&layout; let total=layout_ref.capacity();
    let r=BudgetedBuffer::<u32,Building>::try_allocate(ledger,layout); let mut owner=match r {Ok(m)=>m,Err(e)=>return Err(e)};
    let owner_ref=&mut owner; let mut loan=owner_ref.loan();
    let integer=source.numerator(); let n=integer.magnitude(); let d=source.denominator(); let ns=n.limbs(); let ds=d.limbs();
    let loan_ref=&mut loan; let r=append_part(ns,loan_ref,cancel); let ()=match r {Ok(m)=>m,Err(e)=>return Err(e)};
    let loan_ref=&mut loan; let r=append_part(ds,loan_ref,cancel); let ()=match r {Ok(m)=>m,Err(e)=>return Err(e)};
    drop(loan);
    let r=owner.freeze(total); let frozen=match r {Ok(m)=>m,Err(pair)=>{let (e,owner)=pair; drop(owner); return Err(e);}};
    let r=check_packed(source,frozen,cancel); let checked=match r {Ok(m)=>m,Err(pair)=>{let (e,owner)=pair; drop(owner); return Err(e);}};
    Ok(checked)
}
