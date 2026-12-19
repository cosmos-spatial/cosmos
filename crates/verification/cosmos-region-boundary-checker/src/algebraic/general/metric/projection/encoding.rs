//! 自持参数集按实际需要的端点表达式定容。所有偏移均相对于记录区。
use super::{scalar::compare, super::{Arena,arena::word}};
use crate::error::{capacity_error,observe,rejected,require};
use core::cmp::Ordering::Equal;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::RationalInputLimbs;
use cosmos_memory::{BufferLayout,Frozen};
use cosmos_numeric::IntegerSign;
use cosmos_runtime::BudgetedBuffer;

fn plus(a: usize, b: usize) -> Result<usize> { a.checked_add(b).ok_or_else(capacity_error) }

fn append(data: &mut [u32], cursor: &mut usize, words: &[u32], cancel: CancellationToken<'_>) -> Result<()> {
    let end = plus(*cursor,words.len())?;
    let dst = data.get_mut(*cursor..end).ok_or_else(rejected)?;
    for (out,src) in dst.chunks_mut(256).zip(words.chunks(256)) {
        observe(cancel)?;
        out.copy_from_slice(src);
    }
    *cursor = end;
    Ok(())
}

/// @brief 规划后一次写出完整目录和载荷，失败只释放未发布缓冲。
/// @complexity U 个输出区间，W 个有效载荷字。O(W+U) 复制和 U 次端值比较，局部算术复用。
/// @thread_safety 仅同步读当前目录，冻结完成后仍需独立核验。
pub(super) fn freeze<'l,'a,R>(
    w: &mut Arena<'l,'_>, frame: [RationalInputLimbs<'_>;4], rows: &[R],
    read: impl Fn(&R) -> Result<[&'a [u32];2]>,
    before_freeze: impl FnOnce(&mut [u32]),
) -> Result<BudgetedBuffer<'l,u32,Frozen>> {
    let count = word(rows.len())?;
    let records = plus(rows.len().checked_mul(2).ok_or_else(capacity_error)?,4)?;
    let header = plus(plus(records,2)?,rows.len())?;
    let mut len = 0;
    for r in frame { len = plus(plus(plus(len,3)?,r.numerator.len())?,r.denominator.len())?; }
    for row in rows {
        observe(w.cancel)?;
        for end in read(row)? { len = plus(len,end.len())?; }
    }
    word(len)?;
    let total = plus(header,len)?;
    let mut buf = BudgetedBuffer::try_allocate(w.ledger,BufferLayout::for_capacity(total as u64)?)?;
    {
        let mut loan = buf.loan();
        loan.fill_to(total,0,w.cancel)?;
        let words = loan.as_mut_slice();
        words[0] = count;
        let (head,data) = words[1..].split_at_mut(header-1);
        let (offsets,flags) = head.split_at_mut(records+1);
        let mut pos = 0;
        for (i,r) in frame.into_iter().enumerate() {
            let sign = match r.sign { IntegerSign::Zero=>0, IntegerSign::Positive=>1, IntegerSign::Negative=>2 };
            append(data,&mut pos,&[sign,word(r.numerator.len())?,word(r.denominator.len())?],w.cancel)?;
            append(data,&mut pos,r.numerator,w.cancel)?;
            append(data,&mut pos,r.denominator,w.cancel)?;
            offsets[i+1] = word(pos)?;
        }
        for (i,row) in rows.iter().enumerate() {
            let [a,b] = read(row)?;
            flags[i] = u32::from(compare(w,a,b)? == Equal);
            append(data,&mut pos,a,w.cancel)?;
            offsets[5+2*i] = word(pos)?;
            append(data,&mut pos,b,w.cancel)?;
            offsets[6+2*i] = word(pos)?;
        }
        require(pos == len)?;
        before_freeze(words);
    }
    buf.freeze(total).map_err(|(e,_)|e)
}
