//! 闭投影归并。源端点只读，输出仅保存稳定记录的副本。
use core::cmp::Ordering::{self, Less};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_intersection::try_sort;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

/// @brief 生成按 (左端真值, 原片序号) 递增的排列和最大闭区间并集。
/// @pre spans 已按片序保存两端。order 是同账空目录，compare 是端点的精确全序。
/// @post 相接、相叠以及重合的点均合并。失败或取消时调用方丢弃整个候选。
/// @complexity N 个输入共 O(N log(N+1)) 次比较，O(N) 个临时槽，另计精确比较。
/// @thread_safety 同步独占目录，端点记录在本次处理和后续核验期间保持有效。
pub fn coalesce<'l,T: Copy>(
    spans: &[[T;2]], order: &mut BudgetedScratch<'l,usize>,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    mut compare: impl FnMut(T,T) -> Result<Ordering>,
) -> Result<BudgetedScratch<'l,[T;2]>> {
    if !order.as_slice().is_empty() { return Err(Error::new(ErrorCode::CandidateRejected)); }
    for i in 0..spans.len() {
        if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
        order.push(i)?;
    }
    try_sort(order.as_mut_slice(), |&i,&j| {
        if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
        Ok(compare(spans[i][0],spans[j][0])?.then(i.cmp(&j)))
    })?;
    let mut out = BudgetedScratch::try_allocate(ledger,spans.len())?;
    let mut current: Option<[T;2]> = None;
    for &i in order.as_slice() {
        if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
        let next = spans[i];
        if let Some([a,b]) = current {
            if compare(b,next[0])? != Less {
                current = Some([a,if compare(b,next[1])? == Less { next[1] } else { b }]);
                continue;
            }
            out.push([a,b])?;
        }
        current = Some(next);
    }
    if let Some(row) = current { out.push(row)?; }
    Ok(out)
}
