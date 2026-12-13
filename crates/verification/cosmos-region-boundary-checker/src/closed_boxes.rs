//! 受控异组闭盒扫描。原坐标与盒的绑定、原号和两侧计数由各查询独立核对。

use crate::error::{capacity_error, observe, require};
use core::ops::ControlFlow;
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{try_sort, visit_ranked_cross_closed_boxes};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

#[derive(Clone, Copy)]
pub(crate) struct Source {
    pub index: usize,
    pub bounds: [i64; 4],
}

/// 稠密来源先左后右，同侧按原序号。两轴采用闭端全序，Y 秩从一开始。
pub(crate) struct Orders<'a> {
    pub sources: BudgetedScratch<'a, Source>,
    pub split: usize,
    ends: BudgetedScratch<'a, usize>,
    pub y_ranks: BudgetedScratch<'a, usize>,
    trees: BudgetedScratch<'a, usize>,
}

impl<'a> Orders<'a> {
    /// @brief 先构造完全相同的两轴端点域，再为每组分配独立的活动树。
    /// @pre 先左后右，每组至多 u32::MAX 个，单侧按各自原序。各盒低端不高于高端。
    /// @post 同值时低端先于高端。两轴顺序和 Y 秩未经签发，须与原数据核对。
    /// @complexity N 个来源，O(N log(N+1)) 时间，受控独占暂存 O(N)。
    pub fn from_sources(
        sources: BudgetedScratch<'a, Source>, split: usize, ledger: &'a ResourceLedger,
        cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let sources_count = sources.as_slice().len();
        require(split <= sources_count)?;
        u32::try_from(split).map_err(|_| capacity_error())?;
        u32::try_from(sources_count - split).map_err(|_| capacity_error())?;
        let events = sources_count.checked_mul(2).ok_or_else(capacity_error)?;
        let slots = events.checked_mul(2).ok_or_else(capacity_error)?;
        let tree_slots = events.checked_next_power_of_two().and_then(|n| n.checked_mul(4)).ok_or_else(capacity_error)?;
        let mut ends = BudgetedScratch::try_allocate(ledger, slots)?;
        for axis in [0, 1] {
            for end in 0..events {
                observe(cancel)?;
                ends.push(end)?;
            }
            let axis_ends = &mut ends.as_mut_slice()[axis * events..(axis + 1) * events];
            try_sort(axis_ends, |&a, &b| {
                observe(cancel)?;
                let key = |end: usize| (sources.as_slice()[end / 2].bounds[axis * 2 + end % 2], end % 2, end);
                Ok(key(a).cmp(&key(b)))
            })?;
        }
        let mut y_ranks = zeroed(ledger, events, cancel)?;
        for (rank, &end) in ends.as_slice()[events..].iter().enumerate() {
            observe(cancel)?;
            y_ranks.as_mut_slice()[end] = rank + 1;
        }
        let trees = zeroed(ledger, tree_slots, cancel)?;
        Ok(Self { sources, split, ends, y_ranks, trees })
    }

    pub fn ends(&self) -> (&[usize], &[usize]) {
        self.ends.as_slice().split_at(self.y_ranks.as_slice().len())
    }

    /// 稠密号与左右原序号由同一投影取得，按较晚 X 低端、对侧 Y 低端的顺序访问。
    pub fn visit(&mut self, cancel: CancellationToken<'_>,
        mut emit: impl FnMut([usize; 2], [usize; 2]) -> Result<()>) -> Result<()> {
        self.visit_sources(cancel, |dense, source| emit(dense, dense.map(|i| source[i].index)))
    }

    /// 提供同一排序表的只读来源，核对时无需逐对重算几何外包。
    pub fn visit_sources(&mut self, cancel: CancellationToken<'_>,
        mut emit: impl FnMut([usize; 2], &[Source]) -> Result<()>) -> Result<()> {
        let ranks = self.y_ranks.as_slice();
        let (x, y) = self.ends.as_slice().split_at(ranks.len());
        let source = self.sources.as_slice();
        let tree = self.trees.as_mut_slice();
        let (first, second) = tree.split_at_mut(tree.len() / 2);
        let _ = visit_ranked_cross_closed_boxes(self.split, [y, x],
            |id| [ranks[id * 2], ranks[id * 2 + 1]], [first, second], cancel, |dense| {
                emit(dense, source)?;
                Ok(ControlFlow::Continue(()))
            })?;
        Ok(())
    }
}

fn zeroed<'l>(ledger: &'l ResourceLedger, len: usize, cancel: CancellationToken<'_>)
    -> Result<BudgetedScratch<'l, usize>> {
    let mut slots = BudgetedScratch::try_allocate(ledger, len)?;
    for _ in 0..len {
        observe(cancel)?;
        slots.push(0)?;
    }
    Ok(slots)
}
