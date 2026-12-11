use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::{Bitmap, Building, MarkOutcome, Ready};
use cosmos_runtime::BudgetedBuffer;

/// 对实际 scratch 取得 Loan，完整 prepare/reset 后才返回 Ready。
///
/// prepare/reset 失败分别拆解完整 tuple 并结束返回借用，owner 留外层负责
/// 释放；不使用 restart 或旧位。时间 O(ceil(bits/8))、控制空间 O(1)，
/// 无申请、回调、借用逃逸或并发共享写；取消与低层错误原样返回。
pub(super) fn prepare_marks<'a>(scratch: &'a mut BudgetedBuffer<'_, u8, Building>,
    bits: u64, token: CancellationToken<'_>,
) -> Result<Bitmap<'a, Ready>> {
    let loan = scratch.loan();
    let prepared = Bitmap::prepare(loan, bits);
    let dirty = match prepared {
        Ok(matched_dirty) => matched_dirty,
        Err(prepare_failure) => {
            let (prepare_error, returned_loan) = prepare_failure;
            drop(returned_loan);
            return Err(prepare_error);
        }
    };
    let reset = dirty.reset(token);
    let ready = match reset {
        Ok(matched_ready) => matched_ready,
        Err(reset_failure) => {
            let (reset_error, returned_dirty) = reset_failure;
            drop(returned_dirty);
            return Err(reset_error);
        }
    };
    Ok(ready)
}

/// 首次标记才通过，重复返回 CandidateRejected；其余低层错误保持。
/// 位图已完整 reset 且独占，O(1) 时间/空间，无申请、回调或共享写。
pub(super) fn mark_first(marks: &mut Bitmap<'_, Ready>, bit: u64) -> Result<()> {
    let marked = marks.mark(bit);
    let outcome = marked?;
    match outcome {
        MarkOutcome::FirstMarked => Ok(()),
        MarkOutcome::AlreadyMarked => Err(Error::new(ErrorCode::CandidateRejected)),
    }
}
