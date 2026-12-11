use super::{CdtInput, corridor::{crosses, finite_face, walk}, index_of, material_forward};
use crate::{NONE, arena::Arena, candidate::TriangulationCost, capacity, geometry::incircle, invariant, mismatch, observe};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_pointset_checker::Point;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::mem::size_of;

pub(super) fn recover(
    ledger: &ResourceLedger, arena: &mut Arena<'_>, points: &[Point], input: CdtInput<'_>, cancel: CancellationToken<'_>,
) -> Result<TriangulationCost> {
    let mut anchor = BudgetedScratch::try_allocate_filled(ledger, points.len(), NONE, cancel)?;
    for i in 0..arena.slots() {
        observe(cancel)?;
        if !arena.active(i) { continue; }
        let edge = Arena::edge(i);
        for ray in [edge, Arena::sym(edge)] { anchor.as_mut_slice()[arena.org(ray) as usize] = ray; }
    }
    let mut work = Queue::new(ledger, arena.slots(), cancel)?;
    let mut changed = None;
    let mut cost = TriangulationCost::default();
    let mut source = 0u32;
    for (ring_index, ring) in input.rings().enumerate() {
        let forward = material_forward(ring, ring_index, cancel)?;
        for (index, &a) in ring.iter().enumerate() {
            observe(cancel)?;
            let b = ring[(index + 1) % ring.len()];
            let [a, b] = if forward { [a,b] } else { [b,a] };
            let ends = [index_of(points, a, cancel)?, index_of(points, b, cancel)?];
            install(ledger, arena, points, anchor.as_mut_slice(), &mut work, &mut changed, ends, source, &mut cost, cancel)?;
            source += 1;
        }
    }
    drop(work);
    if let Some(mut changed) = changed {
        legalize(arena, points, anchor.as_mut_slice(), &mut changed, &mut cost, cancel)?;
    }
    Ok(cost)
}

/// 依 Sloan §约束恢复次序，队列内每槽对应当前仍横穿的一条边。非凸片回队尾，
/// 在严格凸片中翻边。新对角线仍横穿时继续排队，否则退出走廊活动集。
fn install<'l>(
    ledger: &'l ResourceLedger, arena: &mut Arena<'_>, points: &[Point], anchor: &mut [u32],
    queue: &mut Queue<'_>, changed: &mut Option<Changed<'l>>, ends: [u32;2],
    source: u32, cost: &mut TriangulationCost, cancel: CancellationToken<'_>,
) -> Result<()> {
    let existing = walk(arena, points, anchor, ends, |edge| {
        if arena.constraint(edge).0 != NONE { return Err(mismatch()); }
        tick(&mut cost.corridor_faces)?;
        queue.push(edge)
    }, cancel)?;
    if existing.is_none() { tick(&mut cost.corridor_faces)?; }
    let segment = ends.map(|p| points[p as usize]);
    let mut blocked = 0;
    while let Some(edge) = queue.pop() {
        observe(cancel)?;
        tick(&mut cost.recovery_attempts)?;
        if convex_pair(arena, points, edge).is_some() {
            let neighbors = arena.flip(edge, anchor);
            if changed.is_none() { *changed = Some(Changed::new(ledger, arena.slots(), cancel)?); }
            let changed = changed.as_mut().ok_or_else(invariant)?;
            changed.push(edge)?;
            for side in neighbors { changed.push(side)?; }
            tick(&mut cost.recovery_flips)?;
            blocked = 0;
            let [a,b] = segment;
            let [c,d] = [arena.org(edge), arena.dst(edge)].map(|p| points[p as usize]);
            if crosses(a,b,c,d) { queue.push(edge)?; }
        } else {
            queue.push(edge)?;
            blocked += 1;
            if blocked == queue.len { return Err(invariant()); }
        }
    }
    let edge = match existing {
        Some(edge) => edge,
        None => walk(arena, points, anchor, ends, |_| Err(invariant()), cancel)?.ok_or_else(invariant)?,
    };
    if arena.constraint(edge).0 != NONE { return Err(mismatch()); }
    arena.set_constraint(edge, source);
    Ok(())
}

/// 严格入圆才翻转。每次降低分片线性抛物线提升面，故无共圆翻转循环。
/// 起网已是 Delaunay，新增约束本身只能豁免检查。仅恢复翻边改变的对角及四侧可产生
/// 新违规。按槽去重，处理后继续收集局部变动，无需遍历所有边。
fn legalize(
    arena: &mut Arena<'_>, points: &[Point], anchor: &mut [u32], changed: &mut Changed<'_>,
    cost: &mut TriangulationCost, cancel: CancellationToken<'_>,
) -> Result<()> {
    while let Some(edge) = changed.pop() {
        observe(cancel)?;
        if arena.constraint(edge).0 != NONE { continue; }
        tick(&mut cost.lawson_attempts)?;
        let Some([a,b,c,d]) = convex_pair(arena, points, edge) else { continue; };
        if incircle(a,b,c,d) <= 0 { continue; }
        let updated = arena.flip(edge, anchor);
        tick(&mut cost.lawson_flips)?;
        for half in updated {
            changed.push(half)?;
        }
    }
    Ok(())
}

fn convex_pair(arena: &Arena<'_>, points: &[Point], edge: u32) -> Option<[Point;4]> {
    let [a, b, c] = finite_face(arena, points, edge)?.map(|half| points[arena.org(half) as usize]);
    let [_, _, d] = finite_face(arena, points, Arena::sym(edge))?.map(|half| points[arena.org(half) as usize]);
    crosses(a, b, c, d).then_some([a,b,c,d])
}

fn tick(value: &mut u64) -> Result<()> {
    *value = value.checked_add(1).ok_or_else(capacity)?;
    Ok(())
}

struct Queue<'l> { storage: BudgetedScratch<'l,u32>, start: usize, len: usize }

impl<'l> Queue<'l> {
    fn new(ledger: &'l ResourceLedger, count: usize, cancel: CancellationToken<'_>) -> Result<Self> {
        Ok(Self { storage: BudgetedScratch::try_allocate_filled(ledger, count, 0, cancel)?, start: 0, len: 0 })
    }

    fn push(&mut self, edge: u32) -> Result<()> {
        let capacity = self.storage.as_slice().len();
        if self.len >= capacity { return Err(invariant()); }
        self.storage.as_mut_slice()[(self.start + self.len) % capacity] = edge;
        self.len += 1;
        Ok(())
    }

    fn pop(&mut self) -> Option<u32> {
        if self.len == 0 { return None; }
        let edge = self.storage.as_slice()[self.start];
        self.start = (self.start + 1) % self.storage.as_slice().len();
        self.len -= 1;
        Some(edge)
    }
}

struct Changed<'l> { queue: Queue<'l>, pending: BudgetedScratch<'l, u8> }

impl<'l> Changed<'l> {
    fn new(ledger: &'l ResourceLedger, slots: usize, cancel: CancellationToken<'_>) -> Result<Self> {
        let queue = Queue::new(ledger, slots, cancel)?;
        let pending = BudgetedScratch::try_allocate_filled(ledger, slots, 0, cancel)?;
        Ok(Self { queue, pending })
    }

    fn push(&mut self, edge: u32) -> Result<()> {
        let slot = Arena::slot(edge);
        if self.pending.as_slice()[slot] == 0 {
            self.queue.push(Arena::edge(slot))?;
            self.pending.as_mut_slice()[slot] = 1;
        }
        Ok(())
    }

    fn pop(&mut self) -> Option<u32> {
        let edge = self.queue.pop()?;
        self.pending.as_mut_slice()[Arena::slot(edge)] = 0;
        Some(edge)
    }
}

pub(super) fn control_bytes() -> u64 {
    size_of::<([Option<Changed<'_>>; 4], [Queue<'_>; 5], [TriangulationCost; 4], [CdtInput<'_>; 4],
        [Point; 22], [u32; 40], [usize; 28], [Result<()>; 8], [CancellationToken<'_>; 6])>() as u64
}
