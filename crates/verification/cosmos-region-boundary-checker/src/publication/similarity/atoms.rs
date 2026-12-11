use super::{circles::Circles, draft::CheckedImage, points::{NONE, Points, number}, split::SplitWork};
use crate::error::{capacity_error, observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

#[derive(Clone, Copy)]
pub(super) struct Atom {
    pub(super) ends: [u32; 2],
    pub(super) source: u32,
    pub(super) next: u32,
}

/// 每条源有向边映为连续 1–3 原子，每个新增严格内部位置只切一次。
pub(super) struct Atoms<'l> {
    rows: BudgetedScratch<'l, Atom>,
    spans: BudgetedScratch<'l, u32>,
}

impl<'l> Atoms<'l> {
    /// @brief 构建完整有向原子覆盖，镜像时交换边端且沿原游走前驱。
    /// @pre 直接像已独立核验。锚点已精确合并，整圆组覆盖实际源所有圆载体。
    /// @post 子边总量 ≤E+2F≤2E。每个原子携带完整来源、闭接续和两侧分量出处。
    /// @complexity E 条边、F 个整圆、L 位许可，O(E L³) 时间与 O(E) 槽及 O(L) 位暂存。
    pub(super) fn build(
        image: &CheckedImage<'_>, points: &Points<'_, '_>, circles: &Circles<'_>, work: &mut SplitWork<'_, '_>,
        ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let count = image.source.shape.edges;
        let max = circles.count().checked_mul(2).and_then(|n| n.checked_add(count)).ok_or_else(capacity_error)?;
        let mut cuts = BudgetedScratch::try_allocate(ledger, count)?;
        for _ in 0..count {
            observe(cancel)?;
            cuts.push([NONE; 2])?;
        }
        for (group, range) in circles.ranges().enumerate() {
            let anchors = group_anchors(image, points, group)?;
            for edge in range {
                observe(cancel)?;
                let geometry = image.data.edge(edge)?.geometry;
                let ends = endpoints(image, points, edge)?;
                cuts.as_mut_slice()[edge] = work.cuts(points, geometry, ends, anchors)?.map(|v| v.unwrap_or(NONE));
            }
        }

        let mut spans = BudgetedScratch::try_allocate(ledger, count.checked_add(1).ok_or_else(capacity_error)?)?;
        let mut total = 0usize;
        for cuts in cuts.as_slice() {
            observe(cancel)?;
            spans.push(number(total)?)?;
            total = total.checked_add(1 + cuts.iter().filter(|&&cut| cut != NONE).count()).ok_or_else(capacity_error)?;
        }
        require(total <= max)?;
        spans.push(number(total)?)?;
        let next = source_adjacency(image, ledger, cancel)?;
        let mut rows = BudgetedScratch::try_allocate(ledger, total)?;
        for edge in 0..count {
            observe(cancel)?;
            let [start, end] = endpoints(image, points, edge)?;
            let chain = [start, cuts.as_slice()[edge][0], cuts.as_slice()[edge][1], end];
            let mut chain = chain.into_iter().filter(|&cut| cut != NONE).peekable();
            let mut previous = chain.next().ok_or_else(rejected)?;
            while let Some(id) = chain.next() {
                let next = if chain.peek().is_some() { number(rows.as_slice().len() + 1)? }
                    else { spans.as_slice()[next.as_slice()[edge] as usize] };
                require(previous != id)?;
                rows.push(Atom { ends: [previous, id], source: number(edge)?, next })?;
                previous = id;
            }
        }
        Ok(Self { rows, spans })
    }

    pub(super) fn len(&self) -> usize { self.rows.as_slice().len() }

    pub(super) fn get(&self, atom: u32) -> Result<Atom> {
        self.rows.as_slice().get(atom as usize).copied().ok_or_else(rejected)
    }

    pub(super) fn iter(&self) -> impl ExactSizeIterator<Item = Atom> + '_ { self.rows.as_slice().iter().copied() }

    fn span(&self, edge: usize) -> Result<&[Atom]> {
        let start = *self.spans.as_slice().get(edge).ok_or_else(rejected)? as usize;
        let end = *self.spans.as_slice().get(edge + 1).ok_or_else(rejected)? as usize;
        self.rows.as_slice().get(start..end).ok_or_else(rejected)
    }

    pub(super) fn check(
        &self, image: &CheckedImage<'_>, points: &Points<'_, '_>, circles: &Circles<'_>,
        work: &mut SplitWork<'_, '_>, cancel: CancellationToken<'_>,
    ) -> Result<()> {
        let max = circles.count().checked_mul(2).and_then(|n| n.checked_add(image.source.shape.edges)).ok_or_else(capacity_error)?;
        require(self.len() <= max)?;
        let mut ranges = circles.ranges().enumerate().peekable();

        // 按实际原游走而非表中后继，核对每条源边的完备原子区间及跨区间接续。
        for w in 0..image.source.shape.walks {
            let walk = image.source.walk(w)?;
            require(walk.edge_count() > 0)?;
            for position in 0..walk.edge_count() {
                observe(cancel)?;
                let edge = walk.edge(position).ok_or_else(rejected)?;
                let next_position = if image.reverse {
                    position.checked_sub(1).unwrap_or(walk.edge_count() - 1)
                } else { (position + 1) % walk.edge_count() };
                let adjacent = walk.edge(next_position).ok_or_else(rejected)?;
                self.check_span(edge, adjacent, image, points, cancel)?;
            }
        }

        for edge in 0..image.source.shape.edges {
            observe(cancel)?;
            if ranges.peek().is_some_and(|(_, r)| edge == r.end) { ranges.next(); }
            let row = self.span(edge)?;
            require((1..=3).contains(&row.len()))?;
            if let Some((group, r)) = ranges.peek() && r.contains(&edge) {
                let mut cuts = [None; 2];
                for (i, atom) in row[..row.len() - 1].iter().enumerate() { cuts[i] = Some(atom.ends[1]); }
                work.check(points, image.data.edge(edge)?.geometry, endpoints(image, points, edge)?,
                    group_anchors(image, points, *group)?, cuts)?;
            } else {
                require(row.len() == 1)?;
            }
        }
        Ok(())
    }

    fn check_span(
        &self, edge: usize, adjacent: usize, image: &CheckedImage<'_>, points: &Points<'_, '_>,
        cancel: CancellationToken<'_>,
    ) -> Result<()> {
        let span = self.span(edge)?;
        let [start, end] = endpoints(image, points, edge)?;
        require((1..=3).contains(&span.len()))?;
        require(span[0].ends[0] == start && span[span.len() - 1].ends[1] == end)?;
        let first = self.spans.as_slice()[edge];
        for (i, atom) in span.iter().enumerate() {
            observe(cancel)?;
            require(atom.source as usize == edge && atom.ends[0] != atom.ends[1])?;
            if let Some(next) = span.get(i + 1) {
                require(atom.next == first.checked_add(number(i + 1)?).ok_or_else(capacity_error)? && atom.ends[1] == next.ends[0])?;
            } else {
                require(atom.next == self.spans.as_slice()[adjacent] && self.get(atom.next)?.ends[0] == atom.ends[1])?;
            }
        }
        Ok(())
    }
}

fn endpoints(image: &CheckedImage<'_>, points: &Points<'_, '_>, edge: usize) -> Result<[u32; 2]> {
    let [a, b] = image.source.edge(edge)?.endpoints;
    let [a, b] = [points.rank(a)?, points.rank(b)?];
    Ok(if image.reverse { [b, a] } else { [a, b] })
}

fn group_anchors(image: &CheckedImage<'_>, points: &Points<'_, '_>, group: usize) -> Result<[u32; 2]> {
    let first = group.checked_mul(2).and_then(|n| n.checked_add(image.data.shape.points)).ok_or_else(capacity_error)?;
    let result = [points.rank(first)?, points.rank(first + 1)?];
    require(result[0] != result[1])?;
    Ok(result)
}

fn source_adjacency<'l>(
    image: &CheckedImage<'_>, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedScratch<'l, u32>> {
    let count = image.source.shape.edges;
    let mut next = BudgetedScratch::try_allocate_filled(ledger, count, NONE, cancel)?;
    for e in 0..count {
        observe(cancel)?;
        let adjacent = image.source.edge(e)?.successor;
        let [id, value] = if image.reverse { [adjacent, e] } else { [e, adjacent] };
        let slot = next.as_mut_slice().get_mut(id).ok_or_else(rejected)?;
        require(*slot == NONE && value < count)?;
        *slot = number(value)?;
    }
    Ok(next)
}
