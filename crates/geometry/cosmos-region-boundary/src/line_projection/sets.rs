//! 同帧规范闭区间的双路升序合并。每次至少消耗一行。
use super::Intervals;
use core::cmp::Ordering::{Greater,Less};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

fn capacity(n: usize, m: usize) -> Result<usize> {
    n.checked_add(m).ok_or_else(|| Error::new(ErrorCode::RepresentationCapacityExceeded))
}

/// @brief 按较小左端消费两源。下一个起点严格越过当前右端时才结束一行。
/// @pre 两份同帧、已核闭集。两端都只借自真实目录。
/// @post 按参数升序交付最大闭区间，包括未被覆盖的单点。取消或失败丢弃整表。
/// @complexity N、M 行共 O(N+M+1) 次精确比较，至多 N+M 行暂存。
/// @thread_safety 同步独占工作区，来源在核验完成前保持有效。
pub fn unite<'l,K,R: Intervals<K>>(
    w: &mut K, [a,b]: [R;2], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedScratch<'l,[R::End;2]>> {
    let (n,m) = (a.count(),b.count());
    let mut rows = BudgetedScratch::try_allocate(ledger,capacity(n,m)?)?;
    let (mut i,mut j) = (0,0);
    let mut current: Option<[R::End;2]> = None;
    while i<n || j<m {
        if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
        let next = if j==m {
            let x = a.row(i)?;
            i += 1;
            x
        } else if i==n {
            let y = b.row(j)?;
            j += 1;
            y
        } else {
            let (x,y) = (a.row(i)?,b.row(j)?);
            if R::compare(w,x[0],y[0])? == Greater { j+=1; y } else { i+=1; x }
        };
        if let Some([left,right]) = current {
            if R::compare(w,right,next[0])? != Less {
                let last = if R::compare(w,right,next[1])? == Less { next[1] } else { right };
                current = Some([left,last]);
                continue;
            }
            rows.push([left,right])?;
        }
        current = Some(next);
    }
    if let Some(row) = current { rows.push(row)?; }
    Ok(rows)
}

/// @brief 普通交保留端点相接。终点较早的一行与对侧后继严格分离，可以淘汰。
/// @pre 已核的同帧输入。终点相等时同步推进，空输入不为输出预留行。
/// @post 返回闭交集的全部行，失败不交付部分表。
/// @complexity N、M 行共 O(N+M+1) 次比较和暂存，另计原端点的精确比较。
/// @thread_safety 原端点仅同步借读，工作账仅属于本次调用。
pub fn intersect<'l,K,R: Intervals<K>>(
    w: &mut K, [a,b]: [R;2], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedScratch<'l,[R::End;2]>> {
    let (n,m) = (a.count(),b.count());
    let cap = if n==0 || m==0 { 0 } else { capacity(n,m)? };
    let mut rows = BudgetedScratch::try_allocate(ledger,cap)?;
    let (mut i,mut j) = (0,0);
    while i<n && j<m {
        if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
        let (x,y) = (a.row(i)?,b.row(j)?);
        let order = R::compare(w,x[1],y[1])?;
        let left = if R::compare(w,x[0],y[0])? == Less { y[0] } else { x[0] };
        let right = if order == Greater { y[1] } else { x[1] };
        if R::compare(w,left,right)? != Greater { rows.push([left,right])?; }
        if order != Greater { i+=1; }
        if order != Less { j+=1; }
    }
    Ok(rows)
}
