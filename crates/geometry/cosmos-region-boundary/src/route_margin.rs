//! 每个原片上归并目标组的最小裕量符号。单个目标可有多次出现，在同位组中至多出现一次。

use core::cmp::Ordering::{self, Equal, Greater, Less};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_intersection::try_sort;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

fn observe(cancel: CancellationToken<'_>) -> Result<()> {
    if cancel.is_cancelled() { Err(Error::new(ErrorCode::Cancelled)) } else { Ok(()) }
}

/// @brief 对内部出现号作间接排序。不同原片按原号，同片按真实参数，同值按原目标号。
/// @pre compare 是上述三项组成的全序，借用本次的精确字区。各号均来自同一个出现表。
/// @post 原表不移动，只产生待核销的排列，失败或取消释放候选。
/// @complexity J 个出现，O(J log(J+1)) 时间，O(J) 受控暂存。
pub fn order<'l>(
    len: usize, mut compare: impl FnMut(usize, usize) -> Result<Ordering>,
    ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedScratch<'l, usize>> {
    let mut ids = BudgetedScratch::try_allocate(ledger, len)?;
    for i in 0..len {
        observe(cancel)?;
        ids.push(i)?;
    }
    try_sort(ids.as_mut_slice(), |&i, &j| {
        observe(cancel)?;
        compare(i, j)
    })?;
    Ok(ids)
}

fn rejected() -> Error { Error::new(ErrorCode::CandidateRejected) }

/// 比较只依赖严格小于和恰等两类数量。未落入扩大闭盒的目标对两项均贡献零。
#[derive(Clone, Copy, Default)]
pub struct Counts {
    below: u32,
    equal: u32,
}

impl Counts {
    fn number(&mut self, value: Ordering) -> Option<&mut u32> {
        match value { Less => Some(&mut self.below), Equal => Some(&mut self.equal), Greater => None }
    }

    fn insert(&mut self, value: Ordering) -> Result<()> {
        if let Some(n) = self.number(value) {
            *n = n.checked_add(1).ok_or_else(rejected)?;
        }
        Ok(())
    }

    fn replace(&mut self, old: Ordering, new: Ordering) -> Result<()> {
        if let Some(n) = self.number(old) {
            *n = n.checked_sub(1).ok_or_else(rejected)?;
        }
        self.insert(new)
    }

    pub fn relation(self) -> Ordering {
        if self.below > 0 { Less } else if self.equal > 0 { Equal } else { Greater }
    }

    /// @brief 从同一左开区间分别更新切点和右开区间，整组完成前不裁决。
    /// @pre ids 覆盖同一时刻的所有出现。read 依次返回左侧、点上、右侧三态。
    /// @post 成功时返回点值，当前计数换成右态。失败须丢弃整次候选。
    /// @complexity O(组长) 时间、常数空间。没有跨调用共享写入。
    pub fn advance(
        &mut self, ids: &[usize], read: impl Fn(usize) -> Result<[Ordering; 3]>, cancel: CancellationToken<'_>,
    ) -> Result<Ordering> {
        let mut point = *self;
        for &id in ids {
            observe(cancel)?;
            let [left, at, right] = read(id)?;
            point.replace(left, at)?;
            self.replace(left, right)?;
        }
        Ok(point.relation())
    }
}

/// 原片首末另计，即使没有内部变化也保留整片。
#[derive(Clone, Copy, Default)]
pub struct Ends {
    start: Counts,
    first: Counts,
    end: Counts,
}

impl Ends {
    pub fn include(&mut self, start: Ordering, first: Ordering, end: Ordering) -> Result<()> {
        self.start.insert(start)?;
        self.first.insert(first)?;
        self.end.insert(end)
    }

    pub fn split(self) -> (Ordering, Counts, Ordering) {
        (self.start.relation(), self.first, self.end.relation())
    }
}
