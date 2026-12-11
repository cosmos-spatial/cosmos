//! 仅比较完整位轮重建的R规范前缀，不按高零工作片长度排序。
use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use crate::compare_step::compare_step;

/// 前件R[..used]与d规范，used来自已完成移位/减法；安全范围失败IIV。
/// 每次既有step至多256对并观察取消，完整返回精确次序；输入只读可别名。
/// 时间O(max(used,d.len))、额外O(1)，无申请、写入、借用逃逸或共享可写状态。
pub(crate) fn compare_div_remainder(remainder:&[u32],used:usize,divisor:&[u32],cancel:CancellationToken<'_>)->Result<Ordering> {
    let range=..used; let found=remainder.get(range); let prefix=match found {Some(prefix)=>prefix,None=>return Err(Error::new(ErrorCode::InternalInvariantViolation))};
    let mut next=used;
    loop {let next_ref=&mut next; let compared=compare_step(prefix,divisor,next_ref,cancel); let outcome=match compared {Ok(outcome)=>outcome,Err(error)=>return Err(error)};
        match outcome {Some(order)=>return Ok(order),None=>()}
    }
}
