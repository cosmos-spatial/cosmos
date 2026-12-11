use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_memory::{Bitmap, Ready};
use super::marks::mark_first;

/// 核不同且严格在 (node,N) 的两孩子，随后只标记父分区 child−1。
/// 先核范围才减一；父位重复即拒绝。精确 u64，O(1) 时间/空间，无申请、
/// 回调或并发共享写；拒绝可留下前段位，调用者不将其解释为完成。
pub(super) fn check_branch(node: u64, left: u64, right: u64, nodes: u64,
    marks: &mut Bitmap<'_, Ready>,
) -> Result<()> {
    let mut invalid = left == right;
    if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
    invalid = left <= node;
    if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
    invalid = left >= nodes;
    if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
    invalid = right <= node;
    if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
    invalid = right >= nodes;
    if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
    let left_bit = left - 1;
    let right_bit = right - 1;
    let mut operation = mark_first(marks, left_bit);
    operation?;
    operation = mark_first(marks, right_bit);
    operation?;
    Ok(())
}
