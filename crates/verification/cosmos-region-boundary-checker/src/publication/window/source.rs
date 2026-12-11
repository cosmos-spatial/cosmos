//! 从真实发布目录借出窄域坐标及有向轮廓。有理幅值超出资格域时不做近似。

use super::PublishedRegion;
use crate::{PublishedRegionEdge, PublishedRegionGeometry, PublishedRegionWalk, RegionCoordinate, RegionPoint, RegionRational, error::{observe, rejected, require}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::{IntegerSign, QuadraticBranch};
use cosmos_region_boundary::{RegionComponentKind::{Exterior, Interior}, window_clip::{ClipPoint, ClipRational as Q}};

pub(super) struct Source<'a> {
    pub region: &'a PublishedRegion,
    pub walk: PublishedRegionWalk<'a>,
}

impl<'a> Source<'a> {
    /// Checker 的源范围从真实目录独立确立，游走覆盖由后续逐边核对。
    pub fn open(region: &'a PublishedRegion) -> Result<Self> {
        require(region.walk_count() == 1 && region.component_count() == 2 && region.point_count() == region.edge_count())?;
        let walk = region.walk(0).ok_or_else(rejected)?;
        let exterior = region.component(0).ok_or_else(rejected)?;
        let interior = region.component(1).ok_or_else(rejected)?;
        require(walk.edge_count() == region.edge_count() && walk.left_component == 1
            && exterior.kind == Exterior && exterior.member_count() == region.edge_count()
            && interior.kind == Interior && interior.member_count() == 1 && interior.member(0) == Some(0))?;
        Ok(Self { region, walk })
    }

    pub fn edge(&self, position: usize) -> Result<Option<Edge<'a>>> {
        let id = self.walk.edge(position).ok_or_else(rejected)?;
        let edge = self.region.edge(id).ok_or_else(rejected)?;
        let [a, b] = edge.endpoints;
        let [a, b] = [self.point(a)?, self.point(b)?];
        let (Some(a), Some(b)) = (a, b) else { return Ok(None); };
        Ok(Some(Edge { id, edge, points: [a, b] }))
    }

    pub fn point(&self, id: usize) -> Result<Option<ClipPoint>> {
        point(self.region, id)
    }

    /// @brief 由实际稳定目录检查一个简单、连续且材料在左的闭游走覆盖全部边和点。
    /// @pre `seen` 为本调用独占零初始化暂存，每个同号点和边共享一字节中的两个不同位。
    /// @complexity N 为源边数。时间和暂存 O(N)，此处只核对目录，不重建源几何。
    pub fn verify_walk(&self, seen: &mut [u8], cancel: CancellationToken<'_>) -> Result<()> {
        require(seen.len() == self.region.edge_count())?;
        let exterior = self.region.component(0).ok_or_else(rejected)?;
        let mut first = None;
        let mut expected = None;
        for id in self.walk.edges() {
            observe(cancel)?;
            let edge = self.region.edge(id).ok_or_else(rejected)?;
            let [origin, destination] = edge.endpoints;
            require(edge.walk == 0 && edge.left_component == 1 && edge.right_component == 0 && exterior.member(id) == Some(id))?;
            let pair = (id, origin);
            if let Some(next) = expected { require(pair == next)?; } else { first = Some(pair); }
            expected = Some((edge.successor, destination));
            for (index, bit) in [(id, 1u8), (origin, 2u8)] {
                let visit = seen.get_mut(index).ok_or_else(rejected)?;
                require(*visit & bit == 0)?;
                *visit |= bit;
            }
        }
        require(first.is_some() && first == expected)
    }
}

pub(super) struct Edge<'a> {
    pub id: usize,
    pub edge: PublishedRegionEdge<'a>,
    pub points: [ClipPoint; 2],
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Bounds {
    pub left: Q,
    pub right: Q,
    pub cut: Q,
    pub top: Q,
}

impl Bounds {
    pub fn contains(&self, [x, y]: ClipPoint) -> bool {
        self.left < x && x < self.right && y < self.top && y != self.cut
    }
}

pub(in crate::publication) fn point(region: &PublishedRegion, index: usize) -> Result<Option<ClipPoint>> {
    let RegionPoint([x, y]) = region.point(index).ok_or_else(rejected)?;
    if x.radical().is_some() || y.radical().is_some() { return Ok(None); }
    Ok(narrow(x.center()).zip(narrow(y.center())).map(|(x, y)| [x, y]))
}

pub(super) fn narrow(value: RegionRational<'_>) -> Option<Q> {
    let [n, d] = parts(value)?;
    if n.unsigned_abs() > u64::from(u32::MAX) || d > i64::from(u16::MAX) { return None; }
    Q::new(n.into(), d.into())
}

/// 圆半径平方通常比中心坐标多出一个幅值字。两字定宽仍受后续各步精确算术约束。
pub(super) fn radius_squared(value: RegionRational<'_>) -> Option<Q> {
    let [n, d] = parts(value)?;
    if n <= 0 { return None; }
    Q::new(n.into(), d.into())
}

pub(super) fn line(geometry: PublishedRegionGeometry<'_>) -> Option<[Q; 3]> {
    let PublishedRegionGeometry::Segment { a, b, c } = geometry else { return None; };
    Some([narrow(a)?, narrow(b)?, narrow(c)?])
}

pub(in crate::publication) fn parts(value: RegionRational<'_>) -> Option<[i64; 2]> {
    let magnitude = |limbs: &[u32]| match limbs {
        [] => Some(0),
        &[low] if low != 0 => Some(u64::from(low)),
        &[low, high] if high != 0 => Some(u64::from(low) | (u64::from(high) << 32)),
        _ => None,
    };
    let n = magnitude(value.numerator_limbs())?;
    let d = i64::try_from(magnitude(value.denominator_limbs())?).ok()?;
    if d <= 0 { return None; }
    let n = match value.sign() {
        IntegerSign::Zero if n == 0 => 0,
        IntegerSign::Positive if n != 0 => i64::try_from(n).ok()?,
        IntegerSign::Negative if n != 0 => i64::try_from(-i128::from(n)).ok()?,
        _ => return None,
    };
    Some([n, d])
}

pub(in crate::publication) fn rational_eq(value: RegionRational<'_>, expected: Q) -> bool {
    parts(value) == Some(expected.parts())
}

pub(in crate::publication) fn algebraic_eq(value: RegionCoordinate<'_>, center: Q, root: Option<(QuadraticBranch, Q)>) -> bool {
    rational_eq(value.center(), center) && match (value.radical(), root) {
        (None, None) => true,
        (Some((branch, number)), Some((expected, square))) => core::mem::discriminant(&branch) == core::mem::discriminant(&expected) && rational_eq(number, square),
        _ => false,
    }
}
