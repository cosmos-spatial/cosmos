//! 对已核验净距图生成定位和来源状态候选。只能借用按行程排序的组。

use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::{BufferLayout, Frozen};
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, ResourceLedger};

/// @brief 以原组参数与所查坐标的实值比较作二分，返回左组号和是否位于该点。
/// @pre H≥2，各组严格递增，查询已在闭域内。比较区只在本次调用中独占。
/// @post 开区间以其左端组编号。未命中且无夹持区间为候选错误，比较失败原样退出。
/// @complexity O(log(H+1)) 次比较，常数辅助空间。
pub fn locate(
    groups: usize, mut compare: impl FnMut(usize) -> Result<Ordering>, cancel: CancellationToken<'_>,
) -> Result<(usize, bool)> {
    let (mut lo, mut hi) = (0, groups);
    while lo < hi {
        observe(cancel)?;
        let i = lo + (hi - lo) / 2;
        match compare(i)? {
            Less => lo = i + 1,
            Greater => hi = i,
            Equal => return Ok((i, true)),
        }
    }
    if lo == 0 || lo == groups { return Err(rejected()); }
    Ok((lo - 1, false))
}

/// @brief 按原位置前向回放，生成查询单元内每个目标的状态字节。
/// @pre groups 迭代至所查左组，含首组和左组。事件取该组点值，开区间取后继。
/// @post 每目标恰写一个三态，未出现的目标沿用上个区间。失败仅清理本次独占暂存。
/// @complexity N 个目标、H 个访问组、K 次出现。O(N+H+K) 时间，N 字节暂存和 N 字节载荷。
pub fn states<'l, I: Iterator<Item = (u32, Ordering, Option<Ordering>)>>(
    targets: u32, groups: impl Iterator<Item = I>, index: usize, event: bool,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedBuffer<'l, u8, Frozen>> {
    observe(cancel)?;
    let count = targets as usize;
    let mut current = BudgetedScratch::try_allocate_filled(ledger, count, 3u8, cancel)?;
    let mut last = None;
    for (i, changes) in groups.enumerate() {
        observe(cancel)?;
        if i > index { return Err(rejected()); }
        last = Some(i);
        for (id, at, after) in changes {
            observe(cancel)?;
            let slot = current.as_mut_slice().get_mut(id as usize).ok_or_else(rejected)?;
            let order = if event && i == index { at } else { after.ok_or_else(rejected)? };
            *slot = match order { Less => 0, Equal => 1, Greater => 2 };
        }
    }
    if last != Some(index) { return Err(rejected()); }
    let layout = BufferLayout::for_capacity(u64::from(targets))?;
    let mut buffer = BudgetedBuffer::try_allocate(ledger, layout)?;
    {
        let mut loan = buffer.loan();
        for &value in current.as_slice() {
            observe(cancel)?;
            if value > 2 { return Err(rejected()); }
            loan.append(value)?;
        }
    }
    buffer.freeze(count).map_err(|(error, _)| error)
}

fn rejected() -> Error { Error::new(ErrorCode::CandidateRejected) }

fn observe(cancel: CancellationToken<'_>) -> Result<()> {
    if cancel.is_cancelled() { Err(Error::new(ErrorCode::Cancelled)) } else { Ok(()) }
}
