//! 同一闭原边的若干命中按盘号及原边号归并。侵入优先于仅接触。
use super::*;

/// 共用的逐行命中表。空材料省略整个表，保留原始查询数。
pub(super) fn count(n:usize,table:Option<&[u32]>,q:usize) -> Option<usize> {
    if q>=n { return None; }
    let Some(words) = table else { return Some(0); };
    (words[q+1] as usize).checked_sub(words[q] as usize)
}

/// O(1) 查已验证的原边号与进入位，越界为 None。
pub(super) fn hit(n:usize,table:Option<&[u32]>,q:usize,k:usize) -> Option<(usize,bool)> {
    if k>=count(n,table,q)? { return None; }
    let words = table?;
    let base = n.checked_add(1)?;
    let record = (words[q] as usize).checked_add(k)?;
    let start = base.checked_add(record.checked_mul(2)?)?;
    let &[piece,enter,..] = words.get(start..)? else { return None; };
    Some((piece as usize,enter!=0))
}

pub(super) fn control() -> u64 {
    size_of::<(
        [Buffer<'_,[usize;3]>;5], [[usize;3];10], [Result<PreparedResult<'_,u32>>;5],
        [BudgetedBuffer<'_,u32,cosmos_memory::Frozen>;3], [BudgetedScratch<'_,u8>;4],
        [disk_audit::Audit<'_, '_>;4], [RegionPieceComponents;6], [&[u32];12],
        [CancellationToken<'_>;8], [usize;92], [u32;22],
    )>() as u64
}

fn word(n:usize) -> Result<u32> { u32::try_from(n).map_err(|_| capacity_error()) }

/// 同一原号的记录按第三列的优先级递增，首次出现即为最小者。
pub(super) fn order(marks:&mut Buffer<'_,[usize;3]>,cancel:CancellationToken<'_>) -> Result<usize> {
    try_sort(marks.as_mut_slice(),|a,b| { observe(cancel)?; Ok(a.cmp(b)) })?;
    let mut size = 0usize;
    let mut prev = None;
    for i in 0..marks.len() {
        observe(cancel)?;
        let row @ [q,source,_] = marks.as_slice()[i];
        if prev!=Some((q,source)) {
            marks.as_mut_slice()[size] = row;
            size += 1;
            prev = Some((q,source));
        }
    }
    let _ = word(size)?;
    Ok(size)
}

/// @brief 输入每项为盘号、原边号、仅接触位。每个原号只取排序后的第一项。
/// @pre 仅含确有命中的单调片，同一次经过的端点可同时属于两片。
/// @post 返回按记录数计的 N+1 个偏移及各项的原号和进入位。长度或编号超限即失败。
/// @complexity N 盘、H 个命中，O(N+H log(H+1))，工作区同账独占。
pub(super) fn freeze<'l>(
    mut marks:Buffer<'l,[usize;3]>, count:usize, ledger:&'l ResourceLedger, cancel:CancellationToken<'_>,
) -> Result<PreparedResult<'l,u32>> {
    let size = order(&mut marks,cancel)?;
    let len = size.checked_mul(2).and_then(|n| n.checked_add(count))
        .and_then(|n| n.checked_add(1)).ok_or_else(capacity_error)?;
    let mut output = BudgetedBuffer::try_allocate(ledger,BufferLayout::for_capacity(len as u64)?)?;
    let mut loan = output.loan();
    let rows = &marks.as_slice()[..size];
    let mut pos = 0;
    for q in 0..count {
        observe(cancel)?;
        loan.append(word(pos)?)?;
        while rows.get(pos).is_some_and(|v| v[0]==q) {
            observe(cancel)?;
            pos += 1;
        }
    }
    require(pos==size)?;
    loan.append(word(pos)?)?;
    for &[_,source,contact] in rows {
        observe(cancel)?;
        loan.append(word(source)?)?;
        loan.append(u32::from(contact==0))?;
    }
    let frozen = output.freeze(len).map_err(|(e,_)| e)?;
    frozen.try_prepare_shared().map_err(|(e,_)| e)
}
