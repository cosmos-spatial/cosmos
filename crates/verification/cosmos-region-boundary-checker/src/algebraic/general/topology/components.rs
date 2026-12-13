use super::{germ::Germ, ray, rotation::Rotation};
use crate::algebraic::general::{
    buffer::{Buffer,filled}, events::{Arrangement,visit_closed_bounds}, generate::Fragments, geometry::{Geometry,Point},
};
use crate::error::{capacity_error,observe,rejected,require};
use cosmos_foundation::Result;
use cosmos_runtime::{BudgetedScratch,ResourceLedger};
use core::cmp::Ordering;

#[derive(Clone,Copy)]
pub(super) struct Anchor<T> {
    pub(super) cycle: usize,
    pub(super) winding: T,
}

pub(super) type Seed<const N: usize> = Anchor<[i64; N]>;

pub(super) fn exterior_seeds<'l,const N:usize>(
    g: &mut Geometry<'_, '_>, fragments: &Fragments<'_>, arrangement: &Arrangement<'_>,
    rotation: &Rotation<'_>, ledger: &'l ResourceLedger, delta_at:impl Fn(usize)->[i64;N],
) -> Result<Buffer<'l,Seed<N>>> {
    horizontal(g, fragments, arrangement, rotation, ledger, [0i64; N], |id| {
        let delta = delta_at(id);
        (delta != [0; N]).then_some(delta)
    }, |score, delta, crossing| {
        for (value, change) in score.iter_mut().zip(delta) {
            let term = crossing.checked_mul(change).ok_or_else(capacity_error)?;
            *value = value.checked_add(term).ok_or_else(capacity_error)?;
        }
        Ok(())
    })
}

/// @brief 从各连通骨架最左点的外扇探测其它骨架。关联由调用者选择。
/// @pre 每轴均已单调细分。只允许跳过经证明对当前消费者无贡献的原子。
/// @post 每个锚各有独立累计值。整数绕数可跳过净零边，逐位置布尔不能跳过。
pub(super) fn horizontal<'l, T: Copy, D>(
    g: &mut Geometry<'_, '_>, fragments: &Fragments<'_>, arrangement: &Arrangement<'_>,
    rotation: &Rotation<'_>, ledger: &'l ResourceLedger, zero: T,
    active: impl Fn(usize) -> Option<D>, mut add: impl FnMut(&mut T, D, i64) -> Result<()>,
) -> Result<Buffer<'l, Anchor<T>>> {
    let cancel = g.eval.cancel;
    let vertices = arrangement.vertices.as_slice();
    let atoms = arrangement.atoms.as_slice();
    let carriers = fragments.carriers.as_slice();
    let mut owned = filled(ledger,vertices.len(),usize::MAX,cancel)?;
    let mut queue = filled(ledger,vertices.len(),0usize,cancel)?;
    let mut bounds = Buffer::new(ledger,0)?;
    let mut seeds = Buffer::new(ledger,0)?;
    let mut starts = Buffer::new(ledger,0)?;
    let groups = owned.as_mut_slice();
    let visits = queue.as_mut_slice();
    for root in 0..vertices.len() {
        observe(cancel)?;
        if groups[root] != usize::MAX { continue; }
        let component = seeds.len();
        let seed = vertices[root];
        let mut half = *rotation.ring(root).last().ok_or_else(rejected)?;
        for &edge in rotation.ring(root) {
            let atom = atoms[edge/2];
            let germ = Germ::new(atom,carriers[atom.carrier],edge%2!=0);
            if !germ.half(g,seed)? { half = edge; }
        }
        seeds.push(Anchor { cycle: rotation.cycles.as_slice()[half], winding: zero },cancel)?;
        starts.push(seed,cancel)?;
        let (mut read,mut write) = (0,1);
        visits[0] = root;
        groups[root] = component;
        let (mut low,mut high) = (seed,seed);
        while read < write {
            observe(cancel)?;
            let vertex = visits[read];
            read += 1;
            let point = vertices[vertex];
            for axis in 0..2 {
                if g.cmp(point[axis],low[axis])? == Ordering::Less { low[axis] = point[axis]; }
                if g.cmp(point[axis],high[axis])? == Ordering::Greater { high[axis] = point[axis]; }
            }
            for &half in rotation.ring(vertex) {
                let next = atoms[half/2].ends[1-half%2];
                if groups[next] == usize::MAX {
                    groups[next] = component;
                    visits[write] = next;
                    write += 1;
                }
            }
        }
        bounds.push([low,high],cancel)?;
    }
    let component_edges = group_atoms(ledger,arrangement,groups,seeds.len(),cancel)?;
    let [offsets,records] = component_edges.each_ref().map(BudgetedScratch::as_slice);
    let boxes = bounds.as_slice();
    visit_closed_bounds(g,boxes,ledger,|g,i,j| {
        for (probe,target) in [(i,j),(j,i)] {
            let point = starts.as_slice()[probe];
            if !in_box(g,point,boxes[target])? { continue; }
            let seed = &mut seeds.as_mut_slice()[probe];
            for &id in &records[offsets[target]..offsets[target+1]] {
                observe(cancel)?;
                let atom = atoms[id];
                let Some(item) = active(id) else { continue };
                let endpoints = atom.ends.map(|id| vertices[id]);
                let (on,crossing) = ray::edge(g,carriers[atom.carrier],endpoints,point)?;
                require(!on)?;
                add(&mut seed.winding, item, crossing)?;
            }
        }
        Ok(())
    })?;
    Ok(seeds)
}

pub(super) fn group_atoms<'l>(
    ledger: &'l ResourceLedger, arrangement: &Arrangement<'_>, groups: &[usize], count: usize,
    cancel: cosmos_foundation::CancellationToken<'_>,
) -> Result<[BudgetedScratch<'l,usize>;2]> {
    let atoms = arrangement.atoms.as_slice();
    let mut offsets = filled(ledger,count.checked_add(1).ok_or_else(capacity_error)?,0usize,cancel)?;
    for atom in atoms {
        observe(cancel)?;
        offsets.as_mut_slice()[groups[atom.ends[0]]+1] += 1;
    }
    let counts = offsets.as_mut_slice();
    for i in 1..counts.len() {
        observe(cancel)?;
        counts[i] = counts[i].checked_add(counts[i-1]).ok_or_else(capacity_error)?;
    }
    let mut ids = filled(ledger,atoms.len(),0usize,cancel)?;
    let mut cursors = filled(ledger,count,0usize,cancel)?;
    for (i,atom) in atoms.iter().enumerate() {
        observe(cancel)?;
        let group = groups[atom.ends[0]];
        let cursor = &mut cursors.as_mut_slice()[group];
        ids.as_mut_slice()[counts[group]+*cursor] = i;
        *cursor += 1;
    }
    Ok([offsets,ids])
}

pub(super) fn in_box(g: &mut Geometry<'_, '_>, p: Point, [low,high]: [Point; 2]) -> Result<bool> {
    for axis in 0..2 {
        if g.cmp(p[axis],low[axis])? == Ordering::Less || g.cmp(p[axis],high[axis])? == Ordering::Greater {
            return Ok(false);
        }
    }
    Ok(true)
}
