use super::{draft::Draft, super::order::{Order, Origin}};
use crate::{error::observe, publication::separate::compare::Keys};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::try_sort;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::cmp::Ordering;

pub(super) struct Maps<'l> {
    pub(super) points: Order<'l>,
    pub(super) edges: Order<'l>,
    pub(super) walks: Order<'l>,
}

impl<'l> Maps<'l> {
    /// @brief 以真实点和有向边键确定稳定号，游走按最小稳定边号编号。
    /// @complexity K 个切口 O(K log(K+1)) 次精确比较和 O(K) 个号槽。
    pub(super) fn build(
        draft: &Draft<'_, '_, '_>, keys: &mut Keys<'_, '_>,
        ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let n = 4 * draft.cuts.len();
        let points = sorted(n, ledger, cancel, |a, b| keys.points(draft.point(a)?, draft.point(b)?))?;
        let edges = sorted(n, ledger, cancel, |a, b| {
            let [a, b] = [draft.edge(a)?, draft.edge(b)?];
            let map = |[x, y]: [usize; 2]| Ok::<_, cosmos_foundation::Error>([points.stable(0, x)?, points.stable(0, y)?]);
            keys.edges([&a, &b], [map(a.endpoints)?, map(b.endpoints)?])
        })?;
        let walks = sorted(draft.cuts.len(), ledger, cancel, |a, b| {
            Ok(cycle(&edges, a)?[0].cmp(&cycle(&edges, b)?[0]))
        })?;
        Ok(Self { points, edges, walks })
    }
}

pub(super) fn cycle(edges: &Order<'_>, group: usize) -> Result<[usize; 4]> {
    let first = 4 * group;
    let mut cycle = [edges.stable(0, first)?, edges.stable(0, first + 1)?,
        edges.stable(0, first + 2)?, edges.stable(0, first + 3)?];
    let least = (0..4).min_by_key(|&i| cycle[i]).unwrap();
    cycle.rotate_left(least);
    Ok(cycle)
}

fn sorted<'l>(
    count: usize, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    mut compare: impl FnMut(usize, usize) -> Result<Ordering>,
) -> Result<Order<'l>> {
    let mut ids = BudgetedScratch::try_allocate(ledger, count)?;
    for id in 0..count {
        observe(cancel)?;
        ids.push(Origin { side: 0, id })?;
    }
    try_sort(ids.as_mut_slice(), |a, b| { observe(cancel)?; compare(a.id, b.id) })?;
    Order::build(ids, [count, 0], count, ledger, cancel)
}
