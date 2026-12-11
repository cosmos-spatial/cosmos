use super::super::{PublishedRegion, PublishedRegionEdge, PublishedRegionGeometry, RegionCoordinate, RegionRational, payload::Payload};
use crate::error::{observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_numeric::IntegerSign;
use cosmos_region_boundary::RegionComponentKind;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

const SMALL_WALKS: usize = 32;

/// 已从实际两份封存输入证明各自无孔、每个内部分量有一个游走且跨侧材料严格分离。
pub(super) struct Separation<'a> {
    sources: [Payload<'a>; 2],
}

impl<'a> Separation<'a> {
    pub(super) fn sources(&self) -> &[Payload<'a>; 2] { &self.sources }
}

#[derive(Clone, Copy)]
pub(crate) struct Bounds([[i64; 2]; 2]);

/// @brief 用每个原内部的完整闭包围盒证明跨侧分离。允许同侧保留原接触。
/// @return 孔、非单游走分量、整数外包超出专用许可、任一跨侧闭盒接触时返回 None。
/// @complexity N 为两侧边总数，G 为大侧游走数，小侧至多 32。O(N+32G) 时间，
/// O(32) 暂存。整圆支撑外包不要求解析弧自身单调。
pub(super) fn certify<'a>(
    sources: [Payload<'a>; 2], ledger: &ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Option<Separation<'a>>> {
    observe(cancel)?;
    let counts = sources.each_ref().map(|source| source.shape.walks);
    for source in &sources {
        if source.shape.walks == 0 || source.shape.components.checked_sub(1) != Some(source.shape.walks) {
            return Ok(None);
        }
        source.verify_directory()?;
        let outside = source.component(0)?;
        if outside.kind != RegionComponentKind::Exterior || outside.member_count() != source.shape.edges {
            return Ok(None);
        }
    }
    let small = usize::from(counts[1] < counts[0]);
    if counts[small] > SMALL_WALKS { return Ok(None); }
    let mut boxes = BudgetedScratch::try_allocate(ledger, counts[small])?;
    for walk in 0..counts[small] {
        let Some(bounds) = enclosure(&sources[small], walk, cancel)? else { return Ok(None); };
        boxes.push(bounds)?;
    }
    for walk in 0..counts[1 - small] {
        let Some(bounds) = enclosure(&sources[1 - small], walk, cancel)? else { return Ok(None); };
        for &other in boxes.as_slice() {
            observe(cancel)?;
            if !bounds.separate(other) { return Ok(None); }
        }
    }
    Ok(Some(Separation { sources }))
}

impl Bounds {
    pub(in crate::publication) fn axes(self) -> [[i64; 2]; 2] { self.0 }

    pub(crate) fn contains(self, point: [i32; 2]) -> bool {
        self.0.into_iter().zip(point).all(|([lo, hi], p)| (lo..=hi).contains(&i64::from(p)))
    }

    pub(crate) fn midpoint(self, axis: usize) -> i64 {
        self.0[axis][0].midpoint(self.0[axis][1])
    }

    pub(crate) fn separate(self, other: Self) -> bool {
        self.0.into_iter().zip(other.0).any(|([lo, hi], [a, b])| hi < a || b < lo)
    }

    pub(crate) fn include(&mut self, other: Self) {
        for ([lo, hi], [a, b]) in self.0.iter_mut().zip(other.0) {
            *lo = (*lo).min(a);
            *hi = (*hi).max(b);
        }
    }

    /// 从冻结载体建立闭整数外包。圆弧使用整个支撑圆，覆盖其真实极值。
    /// 有理分量超出窄域或外包溢出时返回 None，每边使用常数个定宽运算和冻结记录。
    pub(crate) fn for_edge(source: &PublishedRegion, edge: &PublishedRegionEdge<'_>) -> Result<Option<Self>> {
        edge_box(&source.payload(), edge.geometry, edge.endpoints)
    }

    /// 从原数的平方比较独立核实外包，不重做整数根或外包归并。
    pub(crate) fn verify_edge(self, source: &PublishedRegion, edge: &PublishedRegionEdge<'_>) -> Result<()> {
        covers_edge(&source.payload(), edge.geometry, edge.endpoints, self)
    }

    /// 用原冻结数分别检验整条边是否严格位于窗的左、右、下、上。
    /// 位掩码只记录本边可证明的闭半空间分离，调用者须取整个闭游走的共同位。
    /// 单边为常数次有理定宽运算，根大小通过保守整数边距比较，接触时不置位。
    pub(crate) fn strict_sides(self, source: &PublishedRegion, edge: &PublishedRegionEdge<'_>) -> Result<u8> {
        let sides = |[x, y]: [RegionRational<'_>; 2], roots| {
            let mut mask = 0;
            for (axis, (center, root)) in [x, y].into_iter().zip(roots).enumerate() {
                let [lo, hi] = self.0[axis];
                mask |= u8::from(strict_axis(center, root, lo, true)) << (2 * axis);
                mask |= u8::from(strict_axis(center, root, hi, false)) << (2 * axis + 1);
            }
            mask
        };
        match edge.geometry {
            PublishedRegionGeometry::Arc { h, k, radius_squared, .. } =>
                Ok(sides([h, k], [Some(radius_squared); 2])),
            PublishedRegionGeometry::Segment { .. } => {
                let mut mask = 0b1111;
                let payload = source.payload();
                for id in edge.endpoints {
                    let [x, y] = payload.point(id)?.0;
                    mask &= sides([x.center(), y.center()], [x, y].map(|q| q.radical().map(|(_, root)| root)));
                }
                Ok(mask)
            }
        }
    }
}

fn strict_axis(center: RegionRational<'_>, root: Option<RegionRational<'_>>, limit: i64, below: bool) -> bool {
    let Some((num, den)) = small_ratio(center) else { return false; };
    let side = i128::from(limit) * i128::from(den);
    if (below && num >= side) || (!below && num <= side) { return false; }
    let Some(root) = root else { return true; };
    let Some((n, d)) = small_ratio(root) else { return false; };
    let Ok(n) = u64::try_from(n) else { return false; };
    // 单向边距为至多一个 u64。候选整数盒存在严格间隙时，向下取整后
    // 仍严格大于真实根，因此此保守核验覆盖规划器的所有合法排除。
    let Ok(margin) = u64::try_from(num.abs_diff(side) / u128::from(den)) else { return false; };
    u128::from(margin) * u128::from(margin) > u128::from(n / d)
}

fn enclosure(source: &Payload<'_>, walk: usize, cancel: CancellationToken<'_>) -> Result<Option<Bounds>> {
    observe(cancel)?;
    let boundary = source.walk(walk)?;
    let interior = source.component(walk + 1)?;
    if interior.kind != RegionComponentKind::Interior || interior.member_count() != 1
        || interior.member(0) != Some(walk) || boundary.left_component != walk + 1
    {
        return Ok(None);
    }
    let mut proposed: Option<Bounds> = None;
    for id in boundary.edges() {
        observe(cancel)?;
        let edge = source.edge(id)?;
        if edge.walk != walk || edge.left_component != walk + 1 || edge.right_component != 0 {
            return Ok(None);
        }
        let Some(bounds) = edge_box(source, edge.geometry, edge.endpoints)? else { return Ok(None); };
        if let Some(old) = &mut proposed { old.include(bounds); } else { proposed = Some(bounds); }
    }
    let proposed = proposed.ok_or_else(rejected)?;
    // 从原边独立核四侧。产生整数根上界的路径不能自行签发包围见证。
    for id in boundary.edges() {
        observe(cancel)?;
        let edge = source.edge(id)?;
        covers_edge(source, edge.geometry, edge.endpoints, proposed)?;
    }
    Ok(Some(proposed))
}

fn edge_box(source: &Payload<'_>, geometry: PublishedRegionGeometry<'_>, endpoints: [usize; 2]) -> Result<Option<Bounds>> {
    Ok(match geometry {
        PublishedRegionGeometry::Arc { h, k, radius_squared, .. } => {
            let root = Some(radius_squared);
            match (axis_box(h, root), axis_box(k, root)) {
                (Some(x), Some(y)) => Some(Bounds([x, y])),
                _ => None,
            }
        }
        PublishedRegionGeometry::Segment { .. } => {
            let [first, second] = endpoints.map(|id| source.point(id));
            match (point_box(first?.0), point_box(second?.0)) {
                (Some(mut first), Some(second)) => { first.include(second); Some(first) }
                _ => None,
            }
        }
    })
}

fn point_box([x, y]: [RegionCoordinate<'_>; 2]) -> Option<Bounds> {
    let axis = |q: RegionCoordinate<'_>| axis_box(q.center(), q.radical().map(|(_, root)| root));
    Some(Bounds([axis(x)?, axis(y)?]))
}

fn covers_edge(
    source: &Payload<'_>, geometry: PublishedRegionGeometry<'_>, endpoints: [usize; 2], bounds: Bounds,
) -> Result<()> {
    match geometry {
        PublishedRegionGeometry::Arc { h, k, radius_squared, .. } => {
            for (center, sides) in [h, k].into_iter().zip(bounds.0) {
                require(covers_axis(center, Some(radius_squared), sides) == Some(true))?;
            }
        }
        PublishedRegionGeometry::Segment { .. } => {
            for id in endpoints {
                for (coord, sides) in source.point(id)?.0.into_iter().zip(bounds.0) {
                    let root = coord.radical().map(|(_, root)| root);
                    require(covers_axis(coord.center(), root, sides) == Some(true))?;
                }
            }
        }
    }
    Ok(())
}

/// 只供快速资格筛查的窄幅值。任何超出此范围的有效几何仍走通用路径。
pub(in crate::publication) fn small_ratio(value: RegionRational<'_>) -> Option<(i128, u64)> {
    let magnitude = |words: &[u32]| match words {
        [] => Some(0),
        [a] => Some(u64::from(*a)),
        [a, b] => Some(u64::from(*a) | (u64::from(*b) << 32)),
        _ => None,
    };
    let n = i128::from(magnitude(value.numerator_limbs())?);
    let d = magnitude(value.denominator_limbs())?;
    if d == 0 { return None; }
    let negative = matches!(value.sign(), IntegerSign::Negative);
    Some((if negative { -n } else { n }, d))
}

fn axis_box(center: RegionRational<'_>, root: Option<RegionRational<'_>>) -> Option<[i64; 2]> {
    let (n, d) = small_ratio(center)?;
    let d = i128::from(d);
    let floor = n.div_euclid(d);
    let ceiling = floor + i128::from(n.rem_euclid(d) != 0);
    let radius = if let Some(root) = root {
        let (n, d) = small_ratio(root)?;
        let whole = u64::try_from(n).ok()?.div_ceil(d);
        let lower = whole.isqrt();
        i128::from(lower + u64::from(lower * lower != whole))
    } else { 0 };
    Some([i64::try_from(floor - radius).ok()?, i64::try_from(ceiling + radius).ok()?])
}

/// 先比较两端与真实有理中心。对根偏移通过整数保守边距的平方检查，不求根。
/// 两个 i64 边间距离至多 u64::MAX，其平方可完整由 u128 表示。
fn covers_axis(center: RegionRational<'_>, root: Option<RegionRational<'_>>, [lo, hi]: [i64; 2]) -> Option<bool> {
    let (num, den) = small_ratio(center)?;
    let den = i128::from(den);
    let [lo, hi] = [i128::from(lo) * den, i128::from(hi) * den];
    if num < lo || num > hi { return Some(false); }
    let margin = u64::try_from(num.abs_diff(lo).min(num.abs_diff(hi)) / den as u128).ok()?;
    let Some(root) = root else { return Some(true); };
    let (n, d) = small_ratio(root)?;
    let n = u64::try_from(n).ok()?;
    let square = u128::from(margin) * u128::from(margin);
    let (whole, remainder) = (u128::from(n / d), n % d);
    Some(square > whole || (square == whole && remainder == 0))
}

#[cfg(test)]
pub(super) fn test_bad_enclosure(input: &super::super::PublishedRegion, cancel: CancellationToken<'_>) -> Result<()> {
    observe(cancel)?;
    let source = input.payload();
    let walk = source.walk(0)?;
    let edge = source.edge(walk.edge(0).ok_or_else(rejected)?)?;
    covers_edge(&source, edge.geometry, edge.endpoints, Bounds([[0, 0]; 2]))
}
