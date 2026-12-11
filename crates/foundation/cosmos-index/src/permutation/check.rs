use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::{Bitmap, LoanBuffer, MarkOutcome, Ready};
use crate::Domain;
use crate::u64_common::{observe, read_u64, to_u64, to_usize};
use super::PermutationView;

/// 完整检查p为两具体等长域之间的双射，并写入q[p[j]]=j后借出只读视图。
///
/// 顺序为入口取消、域长、机器长度/order长度、逆表/位图容量，再清零位图、
/// 完整初始化逆表及分段检查。预检失败保持原工作前缀；开始后取消或拒绝
/// 仅保留准确初始化值，不发布视图，重试重新开始。p越界/重复为候选拒绝，
/// 域长不等为合同错误；空集合法但仍观察取消，old/new可为同一具体域。
///
/// n为共同域长，时间O(n+ceil(n/8))，外借辅助容量n个u64与ceil(n/8)字节，
/// 无申请、unsafe、回调或并发共享写。全程精确整数；成功后p/q及两域不可
/// 冲突修改/移动，位图借用可结束。清理不分配、不释放owner或擅自退账。
pub fn check_permutation<'o, 'n, 'p, 'q, 'bq, 'bm, K>(
    old_domain: &'o Domain<K>, new_domain: &'n Domain<K>, order: &'p [u64],
    inverse: &'q mut LoanBuffer<'bq, u64>, marks: LoanBuffer<'bm, u8>,
    cancel: CancellationToken<'_>,
) -> Result<PermutationView<'o, 'n, 'p, 'q, K>> where 'bq: 'q {
    let mut operation = observe(cancel);
    operation?;
    let old_len = old_domain.len();
    let new_len = new_domain.len();
    if old_len != new_len { return Err(Error::new(ErrorCode::ContractMismatch)); }
    let converted = to_usize(old_len);
    let n = converted?;
    let order_len = order.len();
    if order_len != n { return Err(Error::new(ErrorCode::CandidateRejected)); }
    let inverse_capacity = inverse.capacity();
    if inverse_capacity < n { return Err(Error::new(ErrorCode::RepresentationCapacityExceeded)); }
    let prepared = Bitmap::prepare(marks, old_len);
    let dirty = match prepared {
        Ok(dirty) => dirty,
        Err((error, returned_loan)) => { let _ = returned_loan; return Err(error); }
    };
    let reset = dirty.reset(cancel);
    let mut ready = match reset {
        Ok(ready) => ready,
        Err((error, returned_dirty)) => { let _ = returned_dirty; return Err(error); }
    };
    operation = inverse.truncate(0); operation?;
    operation = inverse.fill_to(n, 0, cancel); operation?;
    let mut next = 0;
    loop {
        let step = permutation_step(order, old_len, inverse, &mut ready, &mut next, cancel);
        let finished = step?;
        if finished { break; }
    }
    let final_slice = inverse.as_slice();
    let assembled = PermutationView { old_domain, new_domain, order, inverse: final_slice };
    Ok(assembled)
}

/// 生产共用步进：先取消和游标检查，每次至多256项；末段不迟到轮询。
///
/// 调用方已证明等长域、order长度n及完整初始化的逆表/清零位图。完成t项
/// 后p[0,t)互异且均在域内，位图恰记录这些位置，q[p[j]]=j。范围和首次
/// 标记检查先于逆写，写成功才推进游标；错误不交付视图。O(256)时间、
/// O(1)额外空间，精确整数，无申请/回调/共享写。
pub(super) fn permutation_step(
    order: &[u64], n64: u64, inverse: &mut LoanBuffer<'_, u64>,
    marks: &mut Bitmap<'_, Ready>, next: &mut usize, cancel: CancellationToken<'_>,
) -> Result<bool> {
    let mut written = observe(cancel);
    written?;
    let n = order.len();
    if *next > n { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
    let end = *next + core::cmp::min(256, n - *next);
    while *next < end {
        let current = *next;
        let read = read_u64(order, current);
        let old_index = read?;
        if old_index >= n64 { return Err(Error::new(ErrorCode::CandidateRejected)); }
        let converted = to_usize(old_index);
        let old_machine = converted?;
        let rank_result = to_u64(current);
        let rank = rank_result?;
        let marked = marks.mark(old_index);
        let mark = marked?;
        match mark {
            MarkOutcome::FirstMarked => {}
            MarkOutcome::AlreadyMarked => return Err(Error::new(ErrorCode::CandidateRejected)),
        }
        let output = inverse.as_mut_slice();
        written = write_u64(output, old_machine, rank);
        written?;
        *next += 1;
    }
    Ok(*next == n)
}

/// 已初始化逆表内受检写；越界为IIV，O(1)，不读未初始化尾部或申请。
fn write_u64(output: &mut [u64], index: usize, value: u64) -> Result<()> {
    let found = output.get_mut(index);
    match found {
        Some(slot) => { *slot = value; Ok(()) }
        None => Err(Error::new(ErrorCode::InternalInvariantViolation)),
    }
}
