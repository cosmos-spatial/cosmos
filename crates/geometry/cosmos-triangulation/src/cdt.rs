use crate::{arena::Arena, candidate::{Candidate, MeshDimension, dimension}, divide,
    geometry::{orientation, point_key}, mismatch, observe, snapshot, capacity};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_pointset_checker::Point;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::mem::size_of;

mod corridor;
mod material;
mod recovery;

pub(super) fn control_bytes() -> u64 { recovery::control_bytes() }

/// 一个线段外环及互异的严格内孔。环隐式闭合，读回保留原环号和边号。
#[derive(Clone, Copy)]
pub struct CdtInput<'a> { pub outer: &'a [Point], pub holes: &'a [&'a [Point]] }

impl CdtInput<'_> {
    pub fn rings(&self) -> impl Iterator<Item = &[Point]> + '_ {
        core::iter::once(self.outer).chain(self.holes.iter().copied())
    }

    pub fn count(&self, cancel: CancellationToken<'_>) -> Result<usize> {
        let mut count = 0usize;
        for ring in self.rings() {
            observe(cancel)?;
            if ring.len() < 3 { return Err(mismatch()); }
            count = count.checked_add(ring.len()).ok_or_else(capacity)?;
        }
        Ok(count)
    }

    pub fn borrowed_bytes(&self, count: usize) -> Result<u64> {
        self.holes.len().checked_mul(size_of::<&[Point]>())
            .and_then(|roles| roles.checked_add(count.checked_mul(size_of::<Point>())?))
            .and_then(|sum| sum.checked_add(size_of::<Self>())).map(|bytes| bytes as u64).ok_or_else(capacity)
    }
}

/// @brief 从同一有限 Delaunay 起网，在实际邻接走廊恢复各约束，翻转受影响的自由边。
/// @note 无 Steiner 点。遇非原端点触碰、约束相交、重边和错误材料侧均拒绝。
/// @complexity N 站点，D 端点环扫描，K 走廊横穿面，R 恢复尝试，L 局部依法检查。
/// 总时间 O(N log N+D+K+R+L)，存储 O(N)，实际翻边数由源约束分布决定。
pub fn cdt<'l>(ledger: &'l ResourceLedger, input: CdtInput<'_>, count: usize, cancel: CancellationToken<'_>) -> Result<Candidate<'l>> {
    observe(cancel)?;
    Arena::capacity_for(count)?;
    let mut sites = BudgetedScratch::try_allocate(ledger, count)?;
    for ring in input.rings() {
        for &point in ring {
            observe(cancel)?;
            sites.push(point)?;
        }
    }
    if sites.as_slice().len() != count { return Err(mismatch()); }
    cosmos_intersection::try_sort(sites.as_mut_slice(), |a, b| { observe(cancel)?; Ok(point_key(*a).cmp(&point_key(*b))) })?;
    for pair in sites.as_slice().windows(2) {
        observe(cancel)?;
        if pair[0] == pair[1] { return Err(mismatch()); }
    }
    if dimension(sites.as_slice(), cancel)? != MeshDimension::Area { return Err(mismatch()); }
    let mut arena = Arena::new(ledger, count)?;
    let (_, outside) = divide::build(&mut arena, sites.as_slice(), 0, count as u32, cancel)?;
    let cost = recovery::recover(ledger, &mut arena, sites.as_slice(), input, cancel)?;
    let mut mesh = snapshot::export(ledger, sites, &arena, outside, cost, cancel)?;
    drop(arena);
    material::label(ledger, &mut mesh, cancel)?;
    Ok(mesh)
}

fn material_forward(ring: &[Point], index: usize, cancel: CancellationToken<'_>) -> Result<bool> {
    let mut area = 0i128;
    for (i, &a) in ring.iter().enumerate() {
        observe(cancel)?;
        let b = ring[(i + 1) % ring.len()];
        area += orientation(Point::default(), a, b);
    }
    if area == 0 { return Err(mismatch()); }
    Ok((area > 0) == (index == 0))
}

fn index_of(sites: &[Point], point: Point, cancel: CancellationToken<'_>) -> Result<u32> {
    observe(cancel)?;
    sites.binary_search_by_key(&point_key(point), |&p| point_key(p)).map(|i| i as u32).map_err(|_| mismatch())
}
