//! 闭边载体根的选择、全序和正法向邻线扫掠。候选不携带发布凭据。
use super::Mark;
use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken,Error,ErrorCode,Result};
use cosmos_intersection::try_sort;
use cosmos_runtime::{BudgetedScratch,ResourceLedger};

/// 按片序保留的全部实根，T 为调用方提供的稳定临时记录。
#[derive(Clone,Copy)]
pub struct Root<T> {
    pub value: T,
    pub mark: Mark,
}

/// 排序按参数和原根序位，行按左端递增。两者都只在本次受控工作区内有效。
pub struct Candidate<'l,T> {
    pub order: BudgetedScratch<'l,usize>,
    pub rows: BudgetedScratch<'l,[T;2]>,
}

/// @brief 从负无穷向正无穷扫描。所有闭片事件本身都占用，仅在右邻空时结束一行。
/// @pre 根来自同一有理帧，按真实片顺序追加。compare 为参数的精确全序。
/// @post 只在相同参数全部贡献合组后判断成员，孤立点保留。失败无成品。
/// @complexity H 个载体根和 K 个有效根，O(H+K log(K+1)) 次精确操作，O(H+K) 个暂存槽。
/// @thread_safety 同步同账，比较不更改候选或根表。
pub fn sweep<'l,T:Copy>(
    roots: &[Root<T>], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    mut compare: impl FnMut(T,T) -> Result<Ordering>,
) -> Result<Candidate<'l,T>> {
    let mut order = BudgetedScratch::try_allocate(ledger,roots.len())?;
    for (i,root) in roots.iter().enumerate() {
        if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
        if root.mark != Mark::Outside { order.push(i)?; }
    }
    try_sort(order.as_mut_slice(),|&i,&j| {
        if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
        Ok(compare(roots[i].value,roots[j].value)?.then(i.cmp(&j)))
    })?;
    let ids = order.as_slice();
    let mut rows = BudgetedScratch::try_allocate(ledger,ids.len())?;
    let mut start = None;
    let (mut inside,mut along) = (false,false);
    let mut cursor = 0;
    while cursor < ids.len() {
        let t = roots[ids[cursor]].value;
        let a = *start.get_or_insert(t);
        loop {
            if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
            let hit = roots[ids[cursor]];
            match hit.mark {
                Mark::Cross => inside = !inside,
                Mark::Along => along = !along,
                Mark::Contact => {}
                Mark::Outside => return Err(Error::new(ErrorCode::CandidateRejected)),
            }
            cursor += 1;
            if cursor == ids.len() || compare(t,roots[ids[cursor]].value)? != Ordering::Equal { break; }
        }
        if !inside && !along {
            rows.push([a,t])?;
            start = None;
        }
    }
    if start.is_some() {return Err(Error::new(ErrorCode::CandidateRejected));}
    Ok(Candidate {order,rows})
}
