use super::{RegionPointLocation, native::{Circle, QUERY_LIMIT}, rational_circle::RationalCircle};
use crate::{PublishedRegion, error::{capacity_error, observe}};
use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_intersection::try_sort;
use cosmos_pointset_checker::Point;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

pub(super) type Box2 = [[i64; 2]; 2];
const EMPTY: Box2 = [[i64::MAX; 2], [i64::MIN; 2]];

#[derive(Clone, Copy)]
struct Leaf<C> { key: u64, circle: C }

/// 两种定长圆只提供整游走识别、闭盒和圆方程。遍历、访问额度和奇偶合成共用。
pub(super) trait IndexedCircle: Copy {
    fn from_walk(region: &PublishedRegion, id: usize) -> Result<Option<Self>>;
    fn key(self) -> u64;
    fn bounds(self) -> Box2;
    fn location(self, point: [i32; 2]) -> RegionPointLocation;
}

impl IndexedCircle for Circle {
    fn from_walk(region: &PublishedRegion, id: usize) -> Result<Option<Self>> { Circle::from_walk(region, id) }
    fn key(self) -> u64 { morton(self.center) }
    fn bounds(self) -> Box2 { Circle::bounds(self) }
    fn location(self, point: [i32; 2]) -> RegionPointLocation { Circle::location(self, point) }
}

pub(super) fn control_bytes() -> u64 {
    core::mem::size_of::<([BudgetedScratch<'_, Box2>; 3], [BudgetedScratch<'_, Leaf<RationalCircle>>; 3],
        [Option<BudgetedScratch<'_, usize>>; 3], [crate::PublishedRegionWalk<'_>; 3],
        [Box2; 8], [Leaf<RationalCircle>; 6], [usize; usize::BITS as usize], [usize; 48], [i64; 16])>() as u64
}

/// @brief 使用专属闭盒树定位完整圆游走，把少量剩余游走交给精确通用索引。
/// @pre 结果长度与查询数相同，调用方已验证边数等于游走数的两倍。
/// @post 成功返回全部未消费游走的原边号。整数分划不能成树时才重试有理分划，
/// 前一次分划已完全释放。任一树访问耗尽或最终不能分划时，通用路径完整重写结果。
/// @complexity W 为游走数、M 为查询数，排序 O(W log(W+1))，之后至多 64(W+M) 次盒访问。
/// 最多顺序扫描两次游走，O(W) 调用私有存储且至多一棵树。闭盒内的精确平方比较为常数成本。
pub(super) fn locate<'l>(region: &PublishedRegion, queries: &[Point], result: &mut [u8], ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>) -> Result<Option<BudgetedScratch<'l, usize>>>
{
    if let Some((leaves, remainder)) = partition::<Circle>(region, ledger, cancel)? {
        return tree(leaves, remainder, queries, result, ledger, cancel);
    }
    let Some((leaves, remainder)) = partition::<RationalCircle>(region, ledger, cancel)? else { return Ok(None); };
    tree(leaves, remainder, queries, result, ledger, cancel)
}

type Partition<'l, C> = (BudgetedScratch<'l, Leaf<C>>, Option<BudgetedScratch<'l, usize>>);

/// 余边额度为总边数的八分之一，至少两条、最多 512 条。任何未识别游走均以原边整体保留。
fn partition<'l, C: IndexedCircle>(region: &PublishedRegion, ledger: &'l ResourceLedger,
    cancel: CancellationToken<'_>) -> Result<Option<Partition<'l, C>>>
{
    let count = region.walk_count();
    let mut leaves = BudgetedScratch::try_allocate(ledger, count)?;
    let mut remainder = None::<BudgetedScratch<'_, usize>>;
    let remainder_limit = (region.edge_count() / 8).clamp(2, 512);
    for id in 0..count {
        observe(cancel)?;
        if let Some(circle) = C::from_walk(region, id)? {
            leaves.push(Leaf { key: circle.key(), circle })?;
        } else {
            let walk = region.walk(id).ok_or_else(|| Error::new(ErrorCode::InternalInvariantViolation))?;
            let have = remainder.as_ref().map_or(0, |scratch| scratch.as_slice().len());
            if walk.edge_count() > remainder_limit - have { return Ok(None); }
            let remaining = match &mut remainder {
                Some(remaining) => remaining,
                None => remainder.insert(BudgetedScratch::try_allocate(ledger, remainder_limit)?),
            };
            for edge in walk.edges() {
                observe(cancel)?;
                remaining.push(edge)?;
            }
        }
    }
    if leaves.as_slice().is_empty() { return Ok(None); }
    Ok(Some((leaves, remainder)))
}

fn tree<'l, C: IndexedCircle>(mut leaves: BudgetedScratch<'l, Leaf<C>>, remainder: Option<BudgetedScratch<'l, usize>>,
    queries: &[Point], result: &mut [u8], ledger: &'l ResourceLedger, cancel: CancellationToken<'_>)
    -> Result<Option<BudgetedScratch<'l, usize>>>
{
    let leaves = leaves.as_mut_slice();
    try_sort(leaves, |a, b| { observe(cancel)?; Ok(a.key.cmp(&b.key)) })?;
    let width = leaves.len().checked_next_power_of_two().ok_or_else(capacity_error)?;
    let capacity = width.checked_mul(2).ok_or_else(capacity_error)?;
    let mut boxes = BudgetedScratch::try_allocate(ledger, capacity)?;
    for _ in 0..capacity { observe(cancel)?; boxes.push(EMPTY)?; }
    let nodes = boxes.as_mut_slice();
    for (node, leaf) in nodes[width..].iter_mut().zip(leaves.iter()) {
        observe(cancel)?;
        *node = leaf.circle.bounds();
    }
    for index in (1..width).rev() {
        observe(cancel)?;
        let [a, b] = [nodes[2 * index], nodes[2 * index + 1]];
        nodes[index] = [core::array::from_fn(|i| a[0][i].min(b[0][i])),
            core::array::from_fn(|i| a[1][i].max(b[1][i]))];
    }
    let mut visits = leaves.len().checked_add(queries.len()).and_then(|x| x.checked_mul(64)).ok_or_else(capacity_error)?;
    for (q, out) in queries.iter().zip(result) {
        observe(cancel)?;
        let Some(location) = one(leaves, nodes, width, [q.x(), q.y()], &mut visits, cancel)? else { return Ok(None); };
        *out = location as u8;
    }
    Ok(Some(match remainder {
        Some(remaining) => remaining,
        None => BudgetedScratch::try_allocate(ledger, 0)?,
    }))
}

fn one<C: IndexedCircle>(leaves: &[Leaf<C>], boxes: &[Box2], width: usize, q: [i32; 2], remaining: &mut usize, cancel: CancellationToken<'_>)
    -> Result<Option<RegionPointLocation>>
{
    let q2 = q.map(|p| 2 * i64::from(p));
    let mut pending = [0usize; usize::BITS as usize];
    pending[0] = 1;
    let mut used = 1;
    let mut odd = false;
    while used != 0 {
        observe(cancel)?;
        if *remaining == 0 { return Ok(None); }
        *remaining -= 1;
        used -= 1;
        let node = pending[used];
        let [lo, hi] = boxes[node];
        if (0..2).any(|axis| q2[axis] < lo[axis] || q2[axis] > hi[axis]) { continue; }
        if node < width {
            // 每下降一层至多新增一个未展开兄弟，最大深度受可表示的树槽数限制。
            pending[used] = node * 2;
            pending[used + 1] = node * 2 + 1;
            used += 2;
            continue;
        }
        match leaves[node - width].circle.location(q) {
            RegionPointLocation::Boundary => return Ok(Some(RegionPointLocation::Boundary)),
            RegionPointLocation::Interior => odd = !odd,
            RegionPointLocation::Exterior => (),
        }
    }
    Ok(Some(if odd { RegionPointLocation::Interior } else { RegionPointLocation::Exterior }))
}

pub(super) fn morton(center: [i32; 2]) -> u64 {
    morton_key(center.map(|p| (i64::from(p) + QUERY_LIMIT) as u32))
}

pub(crate) fn morton_key(center: [u32; 2]) -> u64 {
    let [x, y] = center.map(|p| spread(u64::from(p)));
    x | (y << 1)
}

fn spread(mut x: u64) -> u64 {
    x = (x | x << 16) & 0x0000_ffff_0000_ffff;
    x = (x | x << 8) & 0x00ff_00ff_00ff_00ff;
    x = (x | x << 4) & 0x0f0f_0f0f_0f0f_0f0f;
    x = (x | x << 2) & 0x3333_3333_3333_3333;
    (x | x << 1) & 0x5555_5555_5555_5555
}
