use super::germ::Germ;
use crate::algebraic::general::{buffer::filled, events::Arrangement, generate::Fragments, geometry::Geometry};
use crate::error::{capacity_error, observe, rejected, require};
use cosmos_foundation::Result;
use cosmos_intersection::try_sort;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
mod check;

pub(super) struct Rotation<'l> {
    pub(super) offsets: BudgetedScratch<'l, usize>,
    pub(super) outgoing: BudgetedScratch<'l, usize>,
    pub(super) next: BudgetedScratch<'l, usize>,
    pub(super) cycles: BudgetedScratch<'l, usize>,
    pub(super) cycle_count: usize,
}

impl<'l> Rotation<'l> {
    pub(super) fn new(
        g: &mut Geometry<'_, '_>, source: &Fragments<'_>, arrangement: &Arrangement<'_>, ledger: &'l ResourceLedger,
    ) -> Result<Self> {
        let cancel = g.eval.cancel;
        let points = arrangement.vertices.as_slice();
        let atoms = arrangement.atoms.as_slice();
        let carriers = source.carriers.as_slice();
        let halves = atoms.len().checked_mul(2).ok_or_else(capacity_error)?;
        let mut offsets = filled(ledger, points.len().checked_add(1).ok_or_else(capacity_error)?, 0usize,cancel)?;
        let counts = offsets.as_mut_slice();
        for atom in atoms {
            observe(cancel)?;
            for v in atom.ends { counts[v+1] += 1; }
        }
        for i in 1..counts.len() {
            observe(cancel)?;
            counts[i] = counts[i].checked_add(counts[i-1]).ok_or_else(capacity_error)?;
        }
        let mut outgoing = filled(ledger, halves, 0usize,cancel)?;
        let mut cursors = filled(ledger, points.len(),0usize,cancel)?;
        for (i,atom) in atoms.iter().enumerate() {
            observe(cancel)?;
            for (direction, vertex) in atom.ends.into_iter().enumerate() {
                let cursor = &mut cursors.as_mut_slice()[vertex];
                outgoing.as_mut_slice()[counts[vertex] + *cursor] = 2*i+direction;
                *cursor += 1;
            }
        }
        drop(cursors);
        let mut successor = filled(ledger,halves,usize::MAX,cancel)?;
        for (v,point) in points.iter().copied().enumerate() {
            observe(cancel)?;
            let ring = &mut outgoing.as_mut_slice()[counts[v]..counts[v+1]];
            let germ = |half: usize| {
                let edge = atoms[half/2];
                Germ::new(edge,carriers[edge.carrier],half%2!=0)
            };
            try_sort(ring, |&a,&b| germ(a).cmp(germ(b),g,point))?;
            for (i, &half) in ring.iter().enumerate() {
                let previous = if i == 0 { ring.len()-1 } else { i-1 };
                successor.as_mut_slice()[half^1] = ring[previous];
            }
        }
        let mut cycles = filled(ledger,halves,usize::MAX,cancel)?;
        let mut cycle_count = 0;
        for start in 0..halves {
            observe(cancel)?;
            if cycles.as_slice()[start] != usize::MAX { continue; }
            let mut half = start;
            loop {
                observe(cancel)?;
                let cycle = &mut cycles.as_mut_slice()[half];
                require(*cycle == usize::MAX)?;
                *cycle = cycle_count;
                half = *successor.as_slice().get(half).ok_or_else(rejected)?;
                require(half < halves)?;
                if half == start { break; }
            }
            cycle_count += 1;
        }
        Ok(Self { offsets, outgoing, next: successor, cycles, cycle_count })
    }

    pub(super) fn ring(&self, v: usize) -> &[usize] {
        &self.outgoing.as_slice()[self.offsets.as_slice()[v]..self.offsets.as_slice()[v+1]]
    }
}
