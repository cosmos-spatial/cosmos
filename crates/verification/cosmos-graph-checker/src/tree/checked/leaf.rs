use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_memory::{Bitmap, Ready};
use super::{arithmetic::add64, marks::mark_first};

/// 先核源号<n，再受检合成 P+source，只标记源分区；重复精确拒绝。
/// P/n 来自固定候选布局；等值键不合并其出现。O(1) 时间/控制空间，无
/// 申请、回调、浮点比较或并发共享写；低层容量错误原样传播。
pub(super) fn check_leaf(source_number: u64, n: u64, parents: u64,
    marks: &mut Bitmap<'_, Ready>,
) -> Result<()> {
    let invalid = source_number >= n;
    if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
    let numeric = add64(parents, source_number);
    let bit = numeric?;
    let marked = mark_first(marks, bit);
    marked
}
