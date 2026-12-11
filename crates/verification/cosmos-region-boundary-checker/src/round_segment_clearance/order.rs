use super::query::Query;
use crate::error::{capacity_error, observe};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{try_sort, visit_ranked_cross_closed_boxes};
use cosmos_region_boundary::round_segment_clearance::RoundSegment;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::ops::ControlFlow;

#[derive(Clone, Copy)]
pub(super) struct Source {
    pub index: usize,
    pub bounds: [i64; 4],
}

/// 稠密来源先左后右，同侧按原序号。两轴采用闭端全序，Y 秩从一开始。
pub(super) struct Orders<'a> {
    pub sources: BudgetedScratch<'a, Source>,
    pub split: usize,
    ends: BudgetedScratch<'a, usize>,
    pub y_ranks: BudgetedScratch<'a, usize>,
    trees: BudgetedScratch<'a, usize>,
}

impl<'a> Orders<'a> {
    /// @brief 建立两轴闭端顺序及两棵同秩域活动树。任一侧无正直径时返回空。
    /// @pre 输入端点均在 P0，直径及阈值均为 u32 整纳米。
    /// @complexity N 为原输入数，时间 O(N log(N+1))，受控暂存 O(N)。
    pub fn build(query: Query<'_>, ledger: &'a ResourceLedger, cancel: CancellationToken<'_>) -> Result<Option<Self>> {
        let mut counts = [0usize; 2];
        for (side, batch) in query.input.into_iter().enumerate() {
            for segment in batch {
                observe(cancel)?;
                counts[side] += usize::from(segment.diameter_nm != 0);
            }
            if counts[side] == 0 { return Ok(None); }
        }
        let sources_count = counts[0].checked_add(counts[1]).ok_or_else(capacity_error)?;
        let events = sources_count.checked_mul(2).ok_or_else(capacity_error)?;
        let slots = events.checked_mul(2).ok_or_else(capacity_error)?;
        let tree_slots = events.checked_next_power_of_two().and_then(|n| n.checked_mul(4)).ok_or_else(capacity_error)?;
        let mut sources = BudgetedScratch::try_allocate(ledger, sources_count)?;
        for input in query.input {
            for (index, &segment) in input.iter().enumerate() {
                observe(cancel)?;
                if segment.diameter_nm != 0 {
                    sources.push(Source { index, bounds: bounds(segment, query.threshold) })?;
                }
            }
        }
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
        Ok(Some(Self { sources, split: counts[0], ends, y_ranks, trees }))
    }

    pub fn ends(&self) -> (&[usize], &[usize]) {
        self.ends.as_slice().split_at(self.y_ranks.as_slice().len())
    }

    /// 稠密号与左右原序号由同一投影取得，按较晚 X 低端、对侧 Y 低端的顺序访问。
    pub fn visit(&mut self, cancel: CancellationToken<'_>,
        mut emit: impl FnMut([usize; 2], [usize; 2]) -> Result<()>) -> Result<()> {
        let ranks = self.y_ranks.as_slice();
        let (x, y) = self.ends.as_slice().split_at(ranks.len());
        let source = self.sources.as_slice();
        let tree = self.trees.as_mut_slice();
        let (first, second) = tree.split_at_mut(tree.len() / 2);
        let _ = visit_ranked_cross_closed_boxes(self.split, [y, x],
            |id| [ranks[id * 2], ranks[id * 2 + 1]], [first, second], cancel, |dense| {
                emit(dense, dense.map(|i| source[i].index))?;
                Ok(ControlFlow::Continue(()))
            })?;
        Ok(())
    }
}

/// 双倍坐标避免把半纳米半径量化。两侧各扩 d+T，端点绝对值至多 10,589,934,590。
pub(super) fn bounds(segment: RoundSegment, threshold: u32) -> [i64; 4] {
    let [a, b] = segment.center;
    let margin = i64::from(segment.diameter_nm) + i64::from(threshold);
    [
        2 * i64::from(a.x().min(b.x())) - margin,
        2 * i64::from(a.x().max(b.x())) + margin,
        2 * i64::from(a.y().min(b.y())) - margin,
        2 * i64::from(a.y().max(b.y())) + margin,
    ]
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
