//! 规范线边与展平来源子区间的双向目录。经过直接借用已发布支撑。
use super::*;
use core::ops::Range;
use cosmos_foundation::CancellationToken;

#[derive(Clone, Copy)]
pub struct Directory<'a> {
    starts: &'a [u32],
    parents: &'a [u32],
}

impl<'a> Directory<'a> {
    pub fn read(wire: &PublishedSupport, words: &'a [u32]) -> Option<Self> {
        Self::from_count(wire.edge_count(), words)
    }

    /// 自持经过表在交付时连同已核目录保存原线边数，不再需要借用原支撑。
    pub(in crate::algebraic::general::boolean) fn from_count(edges: usize, words: &'a [u32]) -> Option<Self> {
        let (starts, parents) = words.split_at_checked(edges.checked_add(1)?)?;
        if starts[0] != 0 || starts[edges] as usize != parents.len() { return None; }
        Some(Self { starts, parents })
    }

    pub fn len(self) -> usize { self.parents.len() }

    pub fn range(self, edge: usize) -> Option<Range<usize>> {
        let &[a, b, ..] = self.starts.get(edge..)? else { return None; };
        (a < b && b as usize <= self.len()).then_some(a as usize..b as usize)
    }

    pub fn parent(self, flat: usize) -> Option<(usize, usize)> {
        let edge = *self.parents.get(flat)? as usize;
        let range = self.range(edge)?;
        if !range.contains(&flat) { return None; }
        Some((edge, flat - range.start))
    }
}

fn small(n: usize) -> Result<u32> { n.try_into().map_err(|_| capacity_error()) }

/// 多个同向或异向的经过共同占一份区间几何，目录规模只随原边和区间数增长。
pub fn draft<'l>(
    wire: &PublishedSupport, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<Buffer<'l, u32>> {
    let head = wire.edge_count().checked_add(1).ok_or_else(capacity_error)?;
    let mut words = Buffer::new(ledger, head)?;
    words.push(0, cancel)?;
    let mut flat = 0usize;
    for e in 0..wire.edge_count() {
        observe(cancel)?;
        let count = wire.edge(e).ok_or_else(rejected)?.subinterval_count();
        flat = flat.checked_add(count).ok_or_else(capacity_error)?;
        words.push(small(flat)?, cancel)?;
    }
    for e in 0..wire.edge_count() {
        observe(cancel)?;
        for _ in words.as_slice()[e]..words.as_slice()[e + 1] {
            words.push(small(e)?, cancel)?;
        }
    }
    Ok(words)
}

/// 从原线边重数展平区间，验证所有前缀、父号及末端。任一原边不能出现空行簇。
pub fn check<'a>(
    wire: &PublishedSupport, words: &'a [u32], cancel: CancellationToken<'_>,
) -> Result<Directory<'a>> {
    let directory = Directory::read(wire, words).ok_or_else(rejected)?;
    let mut flat = 0usize;
    for e in 0..wire.edge_count() {
        observe(cancel)?;
        let count = wire.edge(e).ok_or_else(rejected)?.subinterval_count();
        require(count > 0 && directory.starts[e] as usize == flat)?;
        for _ in 0..count {
            observe(cancel)?;
            require(directory.parents.get(flat).copied().map(|p| p as usize) == Some(e))?;
            flat = flat.checked_add(1).ok_or_else(capacity_error)?;
        }
    }
    require(flat == directory.len())?;
    Ok(directory)
}

/// @pre 目录已核，子区间精确铺满规范线边并继承其方向。
/// @post 线侧每个来源块只占一个子区间，材料块顺序不变。
pub fn stage<'l>(
    g: &mut Geometry<'l, '_>, input: Input<'_>, wire: &PublishedSupport, directory: Directory<'_>,
    ledger: &'l ResourceLedger,
) -> Result<(Fragments<'l>, usize)> {
    stage_pair(g, [input.len(), directory.len()], ledger, |g, side, i| {
        if side == 0 { return read(g, input, i); }
        let (edge, sub) = directory.parent(i).ok_or_else(rejected)?;
        let mut raw = wire.edge_input(edge, g.eval.cancel)?;
        let interval = wire.subinterval(edge, sub).ok_or_else(rejected)?;
        raw.endpoints = interval.endpoints.map(|p| p.0.map(Into::into));
        SourceEdge::from_raw(raw, &mut g.numbers, &mut g.eval)
    })
}

/// 沿真实线边及其区间顺序前进，不使用候选的反向表查源。
/// 用实际原边的载体和方向、当前子区间的两个端点检查每个候选块。
pub fn verify(
    g: &mut Geometry<'_, '_>, f: &Fragments<'_>, split: usize, input: Input<'_>,
    wire: &PublishedSupport, count: usize,
) -> Result<()> {
    let (mut edge, mut sub) = (0usize, 0usize);
    verify_pair(g, f, split, [input.len(), count], |g, side, i, actual| {
        if side == 0 { return bind::check(g, input, i, actual); }
        let parent = wire.edge(edge).ok_or_else(rejected)?;
        let interval = wire.subinterval(edge, sub).ok_or_else(rejected)?;
        let [a, b] = interval.endpoints;
        let mut real = wire.edge_input(edge, g.eval.cancel)?;
        real.endpoints = [a.0.map(Into::into), b.0.map(Into::into)];
        bind::legacy(g, real, actual)?;
        sub += 1;
        if sub == parent.subinterval_count() {
            edge += 1;
            sub = 0;
        }
        Ok(())
    })?;
    require(edge == wire.edge_count() && sub == 0)
}
