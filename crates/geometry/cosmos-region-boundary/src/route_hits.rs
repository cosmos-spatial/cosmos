//! 路径净距筛查的候选归并。扫描顺序与原行程无关，比较相同时须显式取最小原号。

use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_memory::{BufferLayout, Frozen};
use cosmos_runtime::{BudgetedBuffer, ResourceLedger};

#[derive(Clone, Copy)]
pub struct Best(Ordering, u32);

impl Best {
    pub const EMPTY: Self = Self(Greater, u32::MAX);

    /// @brief 在所有切点与非空开区间上取最小比较值，平局取较小片号。
    /// @pre 逐行给出已验的点值及其后开区间，末行无后继。每次只更新一个目标。
    /// @post Greater 不进入命中，等号不覆盖已有的严格小于。O(行数) 时间，常数空间。
    pub fn include(&mut self, piece: u32, rows: impl Iterator<Item = (Ordering, Option<Ordering>)>) {
        for (at, after) in rows {
            let value = at.min(after.unwrap_or(Greater));
            if (value, piece) < (self.0, self.1) { *self = Self(value, piece); }
        }
    }
}

fn observe(cancel: CancellationToken<'_>) -> Result<()> {
    if cancel.is_cancelled() { Err(Error::new(ErrorCode::Cancelled)) } else { Ok(()) }
}

/// @brief 按原目标顺序压紧，先计数再申请恰好两个字每命中的载荷。
/// @pre 每个原目标有一个独占槽。原号各自可用 u32 表示。
/// @post 只冻结候选。载荷与全部未命中目标须一并核验。失败或取消释放未交付缓冲。
/// @complexity M 个目标，O(M) 时间，H 个命中占 2H 个 u64，额外常数空间。
pub fn freeze<'l>(
    best: &[Best], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedBuffer<'l, u64, Frozen>> {
    let capacity = || Error::new(ErrorCode::RepresentationCapacityExceeded);
    let mut size = 0usize;
    for item in best {
        observe(cancel)?;
        if item.0 != Greater { size = size.checked_add(2).ok_or_else(capacity)?; }
    }
    let layout = BufferLayout::for_capacity(u64::try_from(size).map_err(|_| capacity())?)?;
    let mut buffer = BudgetedBuffer::try_allocate(ledger, layout)?;
    {
        let mut loan = buffer.loan();
        for (j, &Best(order, piece)) in best.iter().enumerate() {
            observe(cancel)?;
            let code = match order { Less => 0u64, Equal => 1, Greater => continue };
            let target = u32::try_from(j).map_err(|_| capacity())?;
            loan.append((u64::from(target) << 32) | u64::from(piece))?;
            loan.append(code)?;
        }
    }
    buffer.freeze(size).map_err(|(error, _)| error)
}
