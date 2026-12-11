use super::{super::separate::bounds::Bounds, target::Target};
use crate::{PublishedRegion, error::{capacity_error, observe, rejected, require}};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::try_sort;
use cosmos_region_boundary::RegionComponentKind;
use cosmos_runtime::{BudgetedScratch, LiveCharge, ResourceLedger};
use core::mem::size_of;

#[derive(Clone, Copy)]
struct Node { bounds: Bounds, edge: usize }

#[derive(Clone, Copy)]
struct Leaf { node: Node, key: u64 }

/// 上界来自真实非空叶。检查重新从已认证的原叶盒计算，不读取构造访问列表。
#[derive(Clone, Copy)]
pub(super) struct Seed { slot: usize, pub(super) upper: u128 }

/// 临时闭盒树。叶各含一条真实边，编号域只借同一冻结源。父盒覆盖两子，
/// 空槽只用于补齐末层；树及构造和检查的暂存在调用账目内独占。
pub(super) struct Exterior<'l> {
    nodes: BudgetedScratch<'l, Option<Node>>,
    width: usize,
    _control: Control<'l>,
}

struct Control<'l>(Option<LiveCharge<'l>>);

impl Drop for Control<'_> {
    fn drop(&mut self) {
        if let Some(cost) = self.0.take() { cost.release(); }
    }
}

impl<'l> Exterior<'l> {
    /// @brief 对全部真实边界建立闭盒树。任一原边无法取得可核窄盒时整次回全边。
    /// @pre 该批至少两个 P0 点且至少一个需要原边距离。材料距离保留无孔资格。
    /// @complexity E 条实际边，O(E log(E+1)) 个定长整数操作，O(E) 受控存储。
    pub(super) fn new(source: &PublishedRegion, target: Target, ledger: &'l ResourceLedger, cancel: CancellationToken<'_>)
        -> Result<Option<Self>>
    {
        let count = source.edge_count();
        if count == 0 || (target == Target::Material && !exterior_covers(source)?) { return Ok(None); }
        observe(cancel)?;
        let control = Control(Some(ledger.lock(control_bytes())?.complete()));
        let mut leaves = BudgetedScratch::try_allocate(ledger, count)?;
        let mut extent: Option<Bounds> = None;
        for edge in 0..count {
            observe(cancel)?;
            let source_edge = source.edge(edge).ok_or_else(rejected)?;
            let Some(bounds) = Bounds::for_edge(source, &source_edge)? else { return Ok(None); };
            if let Some(extent) = &mut extent { extent.include(bounds); } else { extent = Some(bounds); }
            leaves.push(Leaf { node: Node { bounds, edge }, key: 0 })?;
        }
        let extent = extent.ok_or_else(rejected)?.axes();
        let leaves = leaves.as_mut_slice();
        for leaf in leaves.iter_mut() {
            observe(cancel)?;
            leaf.key = morton(leaf.node.bounds, extent);
        }
        try_sort(leaves, |a, b| {
            observe(cancel)?;
            Ok(a.key.cmp(&b.key).then(a.node.edge.cmp(&b.node.edge)))
        })?;
        let width = count.checked_next_power_of_two().ok_or_else(capacity_error)?;
        let capacity = width.checked_mul(2).ok_or_else(capacity_error)?;
        let mut nodes = BudgetedScratch::try_allocate(ledger, capacity)?;
        for i in 0..capacity {
            observe(cancel)?;
            nodes.push(i.checked_sub(width).and_then(|i| leaves.get(i)).map(|leaf| leaf.node))?;
        }
        let slots = nodes.as_mut_slice();
        for i in (1..width).rev() {
            observe(cancel)?;
            slots[i] = match (slots[i * 2], slots[i * 2 + 1]) {
                (Some(a), Some(b)) => {
                    let mut bounds = a.bounds;
                    bounds.include(b.bounds);
                    Some(Node { bounds, edge: usize::MAX })
                }
                (Some(a), None) => Some(Node { bounds: a.bounds, edge: usize::MAX }),
                _ => None,
            };
        }
        Ok(Some(Self { nodes, width, _control: control }))
    }

    /// @brief 从实际冻结源独立核对叶一一覆盖及所有实际父子包含关系。
    /// @post 成功后树上的轴分离可用于认证当前源的完整几何，无未核叶或空中间结点。
    /// @complexity O(E) 个定域运算和 O(E) 字节见证表。
    pub(super) fn verify(&self, source: &PublishedRegion, target: Target, ledger: &ResourceLedger, cancel: CancellationToken<'_>)
        -> Result<()>
    {
        let material = target == Target::Material;
        if material { require(exterior_covers(source)?)?; }
        let slots = self.nodes.as_slice();
        let count = source.edge_count();
        require(count != 0)?;
        let width = count.checked_next_power_of_two().ok_or_else(capacity_error)?;
        require(self.width == width && slots.len() == width.checked_mul(2).ok_or_else(capacity_error)?)?;
        require(slots[0].is_none())?;
        let mut seen = BudgetedScratch::try_allocate_filled(ledger, count, 0u8, cancel)?;
        for (i, slot) in slots[width..].iter().enumerate() {
            observe(cancel)?;
            if i >= count { require(slot.is_none())?; continue; }
            let node = slot.ok_or_else(rejected)?;
            let occurrence = seen.as_mut_slice().get_mut(node.edge).ok_or_else(rejected)?;
            require(*occurrence == 0)?;
            *occurrence = 1;
            let edge = source.edge(node.edge).ok_or_else(rejected)?;
            if material { require(edge.right_component == 0)?; }
            node.bounds.verify_edge(source, &edge)?;
        }
        // 固定 E 个互异、域内的原边号已覆盖完整边界。材料模式另核对原外部分量目录。
        if material {
            let area = source.component(0).ok_or_else(rejected)?;
            for edge in area.members() {
                observe(cancel)?;
                let occurrence = seen.as_mut_slice().get_mut(edge).ok_or_else(rejected)?;
                require(*occurrence == 1)?;
                *occurrence = 2;
            }
        }
        for parent in 1..width {
            observe(cancel)?;
            let children = [slots[parent * 2], slots[parent * 2 + 1]];
            let Some(node) = slots[parent] else {
                require(children.into_iter().all(|c| c.is_none()))?;
                continue;
            };
            require(node.edge == usize::MAX && children[0].is_some())?;
            for child in children.into_iter().flatten() {
                require(contains(node.bounds, child.bounds))?;
            }
        }
        Ok(())
    }

    /// 先沿最小整数盒距下降取得有限上界，再按该上界收紧到实际叶的最远角最小值。
    /// 每次更新都持有非空源叶。最坏访问 O(E) 树槽，栈受 usize 槽宽限制。
    pub(super) fn seed(&self, q: [i32; 2], cancel: CancellationToken<'_>) -> Result<Seed> {
        let slots = self.nodes.as_slice();
        let mut slot = 1;
        while slot < self.width {
            observe(cancel)?;
            let mut child = slot * 2;
            let a = slots[child].ok_or_else(rejected)?;
            if let Some(b) = slots[child + 1] && lower(b.bounds, q)? < lower(a.bounds, q)? {
                child += 1;
            }
            slot = child;
        }
        let initial = slots[slot].ok_or_else(rejected)?;
        let mut seed = Seed { upper: upper(initial.bounds, q)?, slot };
        self.walk(&mut seed, |b, seed| Ok(lower(b, q)? <= seed.upper), |slot, node, seed| {
            let upper = upper(node.bounds, q)?;
            if upper < seed.upper { *seed = Seed { upper, slot }; }
            Ok(())
        }, cancel)?;
        Ok(seed)
    }

    /// 已确认目录的实际种子叶必须给出同一有效 U。平方距另由冻结结果核对。
    pub(super) fn verify_seed(&self, seed: Seed, q: [i32; 2]) -> Result<u128> {
        require(seed.slot >= self.width)?;
        let node = self.nodes.as_slice().get(seed.slot).copied().flatten().ok_or_else(rejected)?;
        let [xs, ys] = node.bounds.axes();
        let [qx, qy] = q.map(i128::from);
        let mut furthest = 0;
        for x in xs {
            for y in ys {
                let distance = square_sum([i128::from(x).abs_diff(qx), i128::from(y).abs_diff(qy)])?;
                furthest = furthest.max(distance);
            }
        }
        require(furthest == seed.upper)?;
        Ok(furthest)
    }

    pub(super) fn emit(
        &self, q: [i32; 2], upper: u128, checked: bool, cancel: CancellationToken<'_>,
        mut edge: impl FnMut(usize) -> Result<()>,
    ) -> Result<usize> {
        let mut count = 0usize;
        self.walk(&mut count, |bounds, _| {
            // 检查用任一单轴严格分离，访问的是构造的超集。两支均保留等号。
            if checked {
                Ok(bounds.axes().into_iter().zip(q).all(|([lo, hi], p)| {
                    let p = i64::from(p);
                    let delta = u128::from(p.abs_diff(p.clamp(lo, hi)));
                    delta * delta <= upper
                }))
            } else {
                Ok(lower(bounds, q)? <= upper)
            }
        }, |_, node, count| {
            edge(node.edge)?;
            *count += 1;
            Ok(())
        }, cancel)?;
        Ok(count)
    }

    fn walk<T>(
        &self, state: &mut T, mut enter: impl FnMut(Bounds, &T) -> Result<bool>,
        mut leaf: impl FnMut(usize, Node, &mut T) -> Result<()>, cancel: CancellationToken<'_>,
    ) -> Result<()> {
        let mut pending = [0usize; usize::BITS as usize];
        let mut count = 1;
        pending[0] = 1;
        let nodes = self.nodes.as_slice();
        while count != 0 {
            observe(cancel)?;
            count -= 1;
            let i = pending[count];
            let Some(node) = nodes[i] else { continue; };
            if !enter(node.bounds, state)? { continue; }
            if i >= self.width {
                leaf(i, node, state)?;
            } else {
                // width*2 已受检，最大栈深至多为可表示槽数的位数。
                pending[count] = i * 2 + 1;
                pending[count + 1] = i * 2;
                count += 2;
            }
        }
        Ok(())
    }
}

fn exterior_covers(source: &PublishedRegion) -> Result<bool> {
    let outer = source.component(0).ok_or_else(rejected)?;
    Ok(outer.kind == RegionComponentKind::Exterior && outer.member_count() == source.edge_count())
}

fn contains(outer: Bounds, inner: Bounds) -> bool {
    outer.axes().into_iter().zip(inner.axes()).all(|([lo, hi], [a, b])| lo <= a && a <= b && b <= hi)
}

/// i64 盒与 i32 查询先扩至 i128；差的绝对值最多 2⁶³+2³¹，单轴平方严格小于 2¹²⁷。
fn gaps(bounds: Bounds, q: [i32; 2]) -> [u128; 2] {
    core::array::from_fn(|i| {
        let [lo, hi] = bounds.axes()[i].map(i128::from);
        let q = i128::from(q[i]);
        (lo - q).max(q - hi).max(0) as u128
    })
}

fn square_sum([a, b]: [u128; 2]) -> Result<u128> {
    (a * a).checked_add(b * b).ok_or_else(capacity_error)
}

fn lower(bounds: Bounds, q: [i32; 2]) -> Result<u128> { square_sum(gaps(bounds, q)) }

fn upper(bounds: Bounds, q: [i32; 2]) -> Result<u128> {
    square_sum(core::array::from_fn(|i| {
        let [lo, hi] = bounds.axes()[i].map(i128::from);
        let q = i128::from(q[i]);
        lo.abs_diff(q).max(hi.abs_diff(q))
    }))
}

fn morton(bounds: Bounds, extent: [[i64; 2]; 2]) -> u64 {
    let code = |axis| {
        let [lo, hi]: [i64; 2] = extent[axis];
        let span = u128::from(lo.abs_diff(hi));
        if span == 0 { return 0; }
        let offset = u128::from(lo.abs_diff(bounds.midpoint(axis)));
        (offset * u128::from(u32::MAX) / span) as u32
    };
    crate::point_location::morton_key([code(0), code(1)])
}

fn control_bytes() -> u64 {
    size_of::<([BudgetedScratch<'_, Option<Node>>; 4], [BudgetedScratch<'_, Leaf>; 3],
        [BudgetedScratch<'_, u8>; 3], [LiveCharge<'_>; 3], [Node; 12], [Leaf; 8],
        [Option<Node>; 12], [Seed; 8], [usize; usize::BITS as usize], [usize; 32], [u128; 16])>() as u64
}

#[cfg(test)]
mod tests;
