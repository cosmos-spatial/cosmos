//! 原路径末首粘合的候选。原片顺序固定，禁止按物理坐标去重。

use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::{BufferLayout, Frozen};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger};

/// 一份已验局部切点的候选输入。每片首末各有一行，末行的 after 为空。
#[derive(Clone, Copy)]
pub struct Input {
    pub piece: u32,
    pub parameter: [u64; 10],
    pub at: Ordering,
    pub after: Option<Ordering>,
}

fn code(value: Ordering) -> u64 {
    match value { Less => 0, Equal => 1, Greater => 2 }
}

/// @brief 在每个开区间起点写一行。接头保存前片真实尾坐标，后片坐标恒为零。
/// @pre read 顺序提供所有原切点。闭环首行需另读最后一行。count 是预计交付的行数。
/// @post 仅冻结候选，原号、点值和两侧开区间仍须依据原片投影独立核对。
/// @complexity M 个原切点、K 个输出，O(M) 时间，11K 个 u64。仅在本调用内借用。
pub fn build<'l>(
    total: usize, count: usize, periodic: bool, read: impl Fn(usize) -> Result<Input>,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedBuffer<'l, u64, Frozen>> {
    let capacity = || Error::new(ErrorCode::RepresentationCapacityExceeded);
    let last = total.checked_sub(1).ok_or_else(|| Error::new(ErrorCode::CandidateRejected))?;
    let size = count.checked_mul(11).ok_or_else(capacity)?;
    let layout = BufferLayout::for_capacity(u64::try_from(size).map_err(|_| capacity())?)?;
    let mut buffer = BudgetedBuffer::try_allocate(ledger, layout)?;
    {
        let mut loan = buffer.loan();
        let mut incoming = if periodic { Some(read(last)?) } else { None };
        for i in 0..total {
            if cancel.is_cancelled() { return Err(Error::new(ErrorCode::Cancelled)); }
            let row = read(i)?;
            if row.after.is_none() && (periodic || i < last) {
                incoming = Some(row);
                continue;
            }
            let joined = incoming.is_some();
            let source = incoming.take().unwrap_or(row);
            let tag = (u64::from(source.piece) << 32) | (u64::from(joined) << 4)
                | code(row.at) | (row.after.map_or(3, code) << 2);
            loan.append(tag)?;
            for word in source.parameter { loan.append(word)?; }
        }
    }
    buffer.freeze(size).map_err(|(error, _)| error)
}
