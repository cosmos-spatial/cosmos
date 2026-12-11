//! 从实际发布输入核对横截事件覆盖及冻结目录，签发无孔且互不相触的帽分量。

#[path = "check_geometry.rs"]
mod geometry;

use super::{PublishedRegion, source::{Bounds, Edge, Source, algebraic_eq}};
use crate::{PublishedRegionGeometry, RegionCoordinate, RegionPoint,
    error::{observe, rejected, require}, publication::payload::Payload};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_region_boundary::{RegionComponentKind::{Exterior, Interior}, window_clip::{ClipPoint, ClipRational as Q}};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

/// @brief 核验发布形状、所有真实源边、横截根及冻结后的稳定编号和记录。
/// @pre 两个输入是真实、已发布区域，data 借已冻结载荷，矩形位置指向实际输入。
/// @post 成功时冻结目录恰保存两源区域的正则交，且每个输出引用均按规范编号解释。
/// @complexity N 为源边数，M 为结果边数，L 为记录幅值字数。时间 O(N+M+L)，受控空间 O(N+M)。
pub(super) fn verify(
    inputs: [&PublishedRegion; 2], rectangle_input: usize, data: &Payload<'_>, ledger: &ResourceLedger,
    cancel: CancellationToken<'_>,
) -> Result<()> {
    observe(cancel)?;
    let window = inputs.get(rectangle_input).ok_or_else(rejected)?;
    let (bounds, chord) = geometry::rectangle(window, cancel)?;
    let source = Source::open(inputs[1 - rectangle_input])?;
    {
        let count = source.region.edge_count();
        let mut seen = BudgetedScratch::try_allocate(ledger, count)?;
        for _ in 0..count {
            observe(cancel)?;
            seen.push(0u8)?;
        }
        source.verify_walk(seen.as_mut_slice(), cancel)?;
    }
    let start = rightmost(&source, &bounds, cancel)?;
    let shape = data.shape;
    require(shape.walks != 0 && shape.points == shape.edges && shape.components == shape.walks + 1)?;
    data.verify_directory()?;
    let upper_count = shape.edges.checked_sub(shape.walks).ok_or_else(rejected)?;
    let mut order = BudgetedScratch::try_allocate(ledger, upper_count)?;
    for _ in 0..upper_count {
        observe(cancel)?;
        order.push(usize::MAX)?;
    }
    let mut audit = Audit { data, chord, cut: bounds.cut, order: order.as_mut_slice(), previous_left: None,
        point: shape.points, walk: shape.walks, cancel };
    audit.scan(&source, &bounds, start)?;
    require(audit.point == 0 && audit.walk == 0)?;
    let mut previous = None;
    for &source_id in order.as_slice() {
        observe(cancel)?;
        require(source_id != usize::MAX && previous < Some(source_id))?;
        previous = Some(source_id);
    }

    let exterior = data.component(0)?;
    require(exterior.kind == Exterior && exterior.member_count() == shape.edges)?;
    for (i, member) in exterior.members().enumerate() {
        observe(cancel)?;
        require(i == member)?;
    }
    Ok(())
}

/// 从所有待截源边中找最右入口，独立于候选的游走回绕位置。
fn rightmost(source: &Source<'_>, bounds: &Bounds, cancel: CancellationToken<'_>) -> Result<usize> {
    let mut rightmost: Option<(Q, usize)> = None;
    for position in 0..source.walk.edge_count() {
        observe(cancel)?;
        let edge = source.edge(position)?.ok_or_else(rejected)?;
        let [start, end] = edge.points;
        let rises = start[1] < bounds.cut && bounds.cut < end[1];
        if (rises || matches!(edge.edge.geometry, PublishedRegionGeometry::Arc { .. }))
            && rightmost.is_none_or(|(x, _)| x < start[0]) {
            rightmost = Some((start[0], position));
        }
    }
    Ok(rightmost.ok_or_else(rejected)?.1)
}

struct Audit<'a, 'b, 'c> {
    data: &'a Payload<'b>,
    chord: PublishedRegionGeometry<'a>,
    cut: Q,
    order: &'a mut [usize],
    previous_left: Option<Q>,
    point: usize,
    walk: usize,
    cancel: CancellationToken<'c>,
}

pub(super) fn control_bytes() -> usize { 2 * core::mem::size_of::<Audit<'_, '_, '_>>() }

impl<'b> Audit<'_, 'b, '_> {
    /// 每条源边恰处理一次。下方线段无需输出，单弧或相邻上、下穿线段各对应一个帽。
    /// 各帽弧或斜边始终从右向左，内部在其下方。从窗上方的外部向下逐列看，
    /// 横截水平线以上的材料恰到这条上边；严格分开的投影排除帽之间的黏连和孔。
    fn scan(&mut self, source: &Source<'_>, bounds: &Bounds, start: usize) -> Result<()> {
        let len = source.walk.edge_count();
        let mut rising = None;
        for step in 0..len {
            observe(self.cancel)?;
            let edge = source.edge((start + step) % len)?.ok_or_else(rejected)?;
            let [a, b] = edge.points;
            require(bounds.contains(a) && bounds.contains(b))?;
            if matches!(edge.edge.geometry, PublishedRegionGeometry::Arc { .. }) {
                require(rising.is_none())?;
                let [left, right] = self.index_cap(a, b, None, &edge, None)?;
                geometry::arc(&edge, bounds, [left, right])?;
            } else {
                match (a[1] < self.cut, b[1] < self.cut) {
                    (true, true) => require(rising.is_none())?,
                    (true, false) => {
                        require(rising.is_none())?;
                        rising = Some(edge);
                    }
                    (false, true) => {
                        let right = rising.take().ok_or_else(rejected)?;
                        let [base, peak] = right.points;
                        require(right.edge.endpoints[1] == edge.edge.endpoints[0] && peak == a && b[0] < peak[0] && peak[0] < base[0])?;
                        let [left_root, right_root] = self.index_cap(base, b, Some(peak), &right, Some(&edge))?;
                        geometry::line(edge.edge.geometry, self.cut, left_root)?;
                        geometry::line(right.edge.geometry, self.cut, right_root)?;
                    }
                    (false, false) => return Err(rejected()),
                }
            }
        }
        require(rising.is_none())
    }

    /// 验证弦、两侧材料、精确游走、分量归属与每条上边的源身份。
    fn index_cap(
        &'_ mut self, right: ClipPoint, left: ClipPoint, peak: Option<ClipPoint>,
        first: &Edge<'_>, second: Option<&Edge<'_>>,
    ) -> Result<[RegionCoordinate<'b>; 2]> {
        // 真交根严格缩在基底投影内。相邻基底即使共端，两个成品也保持正宽间隙。
        require(left[0] < right[0] && self.previous_left.is_none_or(|x| right[0] <= x))?;
        self.previous_left = Some(left[0]);
        let size = if second.is_some() { 3 } else { 2 };
        let start = self.point.checked_sub(size).ok_or_else(rejected)?;
        self.point = start;
        let last = start + size - 1;
        self.walk = self.walk.checked_sub(1).ok_or_else(rejected)?;
        let walk = self.walk;
        let RegionPoint([lx, ly]) = self.data.point(start)?;
        let RegionPoint([rx, ry]) = self.data.point(last)?;
        require(algebraic_eq(ly, self.cut, None) && algebraic_eq(ry, self.cut, None))?;
        if let Some(peak) = peak {
            let RegionPoint(point) = self.data.point(start + 1)?;
            require(point.into_iter().zip(peak).all(|(actual, expected)| algebraic_eq(actual, expected, None)))?;
        }
        let row = self.data.walk(walk)?;
        require(row.left_component == walk + 1 && row.edge_count() == size && row.edge(0) == Some(walk))?;
        let upper = row.edge(1).ok_or_else(rejected)?;
        self.require_edge(walk, [start, last], upper, self.chord)?;
        if let Some(second) = second {
            let next = row.edge(2).ok_or_else(rejected)?;
            self.require_edge(upper, [last, start + 1], next, first.edge.geometry)?;
            self.require_edge(next, [start + 1, start], walk, second.edge.geometry)?;
            self.rank(next, second.id)?;
        } else {
            self.require_edge(upper, [last, start], walk, first.edge.geometry)?;
        }
        self.rank(upper, first.id)?;
        let component = self.data.component(walk + 1)?;
        require(component.kind == Interior && component.member_count() == 1 && component.member(0) == Some(walk))?;
        Ok([lx, rx])
    }

    fn rank(&mut self, number: usize, source: usize) -> Result<()> {
        let number = number.checked_sub(self.data.shape.walks).ok_or_else(rejected)?;
        let slot = self.order.get_mut(number).ok_or_else(rejected)?;
        require(*slot == usize::MAX)?;
        *slot = source;
        Ok(())
    }

    fn require_edge(&self, number: usize, endpoints: [usize; 2], next: usize, geometry: PublishedRegionGeometry<'_>) -> Result<()> {
        observe(self.cancel)?;
        let edge = self.data.edge(number)?;
        require(edge.endpoints == endpoints && edge.walk == self.walk && edge.successor == next
            && edge.left_component == self.walk + 1 && edge.right_component == 0)?;
        geometry::same(edge.geometry, geometry, self.cancel)
    }
}
