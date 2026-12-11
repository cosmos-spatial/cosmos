//! 验证层的有界真实复制；初始化前缀不等于完整自然数。

use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_memory::LoanBuffer;
use crate::common::{observe,read_u32};

/// 每步先取消再复制至多 256 字；末段完成不增加尾观察。
/// 前件：loan 容量≥source.len，初始长度0；next 与 Loan.len 同步。
/// 成功准确复制全部输入；失败只留下准确已初始化前缀，不能建立 NaturalRef。
/// O(n) 时间/O(1) 额外空间，n 为输入字数；无申请、回调或共享写，
/// 输入只读且与 loan 不重叠，借用不逃逸本次调用。
pub(super) fn copy_left(source: &[u32], loan: &mut LoanBuffer<'_,u32>, cancel: CancellationToken<'_>) -> Result<()> {
    let mut next = 0_usize;
    loop {
        let cursor = &mut next;
        let stepped = copy_step(source,loan,cursor,cancel);
        let finished = match stepped { Ok(finished) => finished, Err(error) => return Err(error) };
        if finished { return Ok(()); }
    }
}

/// 真实 Loan 追加一步，先观察取消，再维护长度/游标同进度。
/// 前件：Loan.len==next、容量≥source.len；bad_start 返回 IIV。
/// count≤n−start，故 stop≤n、index<n 且 index+1≤n，原生运算可表示。
/// append 成功后才增长游标；错误保持准确前缀。固定 O(1) 时间/空间，
/// 不分配或修改源，不在段内轮询；256 是工作界，不是响应时延。
pub(super) fn copy_step(source: &[u32], loan: &mut LoanBuffer<'_,u32>, next: &mut usize, cancel: CancellationToken<'_>) -> Result<bool> {
    let observed = observe(cancel);
    match observed { Ok(()) => (), Err(error) => return Err(error) }
    let n = source.len();
    let start = *next;
    let bad_start = start > n;
    if bad_start { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let remaining = n - start;
    let small = remaining < 256;
    let count = if small { remaining } else { 256 };
    let stop = start + count;
    loop {
        let active = *next < stop;
        if !active { break; }
        let index = *next;
        let read = read_u32(source,index);
        let value = match read { Ok(value) => value, Err(error) => return Err(error) };
        let appended = loan.append(value);
        match appended { Ok(()) => (), Err(error) => return Err(error) }
        let new_next = index + 1;
        *next = new_next;
    }
    let finished = *next == n;
    Ok(finished)
}
