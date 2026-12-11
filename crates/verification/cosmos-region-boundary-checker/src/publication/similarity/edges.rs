use super::{
    atoms::Atoms, circles::same_carrier, draft::CheckedImage, points::{NONE, Points, number, same_words},
    super::{PublishedRegionEdge, payload::Payload, separate::compare::Keys},
};
use crate::error::{observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::try_sort;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::{cmp::Ordering, mem::discriminant};

#[derive(Clone, Copy)]
struct Block {
    first: u32,
    last: u32,
}

pub(super) struct Edges<'l> {
    blocks: BudgetedScratch<'l, Block>,
    inverse: BudgetedScratch<'l, u32>,
}

impl<'l> Edges<'l> {
    /// @brief 从每个必要起点沿同一游走延伸到首个必要终点，按规范目标键排序。
    /// @pre 原子已完整覆盖规范源的像，点号与真实顺序一致。
    /// @post 每个原子恰归一非空连续块，原子之间的普通人工缝从永久目录消失。
    /// @complexity N 个原子、M 个目标边、L 位比较许可，O(N+M log(M+1)L³) 时间和 O(N) 个槽。
    pub(super) fn build(
        image: &CheckedImage<'_>, points: &Points<'_, '_>, atoms: &Atoms<'_>, keys: &mut Keys<'_, '_>,
        ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let mut blocks = BudgetedScratch::try_allocate(ledger, atoms.len())?;
        let mut visited = BudgetedScratch::try_allocate_filled(ledger, atoms.len(), NONE, cancel)?;
        for (ix, atom) in atoms.iter().enumerate() {
            observe(cancel)?;
            if points.stable(atom.ends[0])?.is_none() { continue; }
            let first = number(ix)?;
            let mut last = first;
            loop {
                observe(cancel)?;
                let slot = &mut visited.as_mut_slice()[last as usize];
                require(*slot == NONE)?;
                *slot = first;
                let atom = atoms.get(last)?;
                if points.stable(atom.ends[1])?.is_some() { break; }
                last = atom.next;
            }
            blocks.push(Block { first, last })?;
        }

        try_sort(blocks.as_mut_slice(), |&a, &b| {
            let [a, b] = [geometry(image, points, atoms, a)?, geometry(image, points, atoms, b)?];
            keys.edges([&a, &b], [a.endpoints, b.endpoints])
        })?;

        let mut inverse = BudgetedScratch::try_allocate_filled(ledger, atoms.len(), NONE, cancel)?;
        for (stable, block) in blocks.as_slice().iter().enumerate() {
            observe(cancel)?;
            inverse.as_mut_slice()[block.first as usize] = number(stable)?;
        }
        // inverse 只由块起点索引。完整原子覆盖由下方独立扫描证明。
        Ok(Self { blocks, inverse })
    }

    pub(super) fn len(&self) -> usize { self.blocks.as_slice().len() }

    pub(super) fn edge<'a>(
        &self, index: usize, image: &CheckedImage<'a>, points: &Points<'_, '_>, atoms: &Atoms<'_>,
    ) -> Result<PublishedRegionEdge<'a>> {
        let &block = self.blocks.as_slice().get(index).ok_or_else(rejected)?;
        let mut row = geometry(image, points, atoms, block)?;
        let next = atoms.get(block.last)?.next;
        let stable = *self.inverse.as_slice().get(next as usize).ok_or_else(rejected)?;
        require(stable != NONE)?;
        row.successor = stable as usize;
        Ok(row)
    }

    pub(super) fn source(&self, index: usize, atoms: &Atoms<'_>) -> Result<usize> {
        let row = self.blocks.as_slice().get(index).ok_or_else(rejected)?;
        Ok(atoms.get(row.first)?.source as usize)
    }

    /// 核对全部实际目标边及其非空原子块。原子计数和逐个占用拒绝遗漏/借用，
    /// 逆表只辅助定位下一个实际块。连续同向开区间互不重叠，支撑严格为块端定义的弧。
    pub(super) fn check(
        &self, image: &CheckedImage<'_>, points: &Points<'_, '_>, atoms: &Atoms<'_>, output: &Payload<'_>,
        incidence: &super::incidence::Incidence<'_>, keys: &mut Keys<'_, '_>, ledger: &ResourceLedger,
        cancel: CancellationToken<'_>,
    ) -> Result<()> {
        require(output.shape.edges == self.len())?;
        let mut used = BudgetedScratch::try_allocate_filled(ledger, atoms.len(), 0u8, cancel)?;
        let mut covered = 0;
        let mut previous: Option<PublishedRegionEdge<'_>> = None;
        for (id, &block) in self.blocks.as_slice().iter().enumerate() {
            observe(cancel)?;
            let actual = output.edge(id)?;
            let first = atoms.get(block.first)?;
            let end = atoms.get(block.last)?;
            require(Some(actual.endpoints[0]) == points.stable(first.ends[0])?.map(|n| n as usize)
                && Some(actual.endpoints[1]) == points.stable(end.ends[1])?.map(|n| n as usize)
                && actual.endpoints[0] != actual.endpoints[1])?;
            let source = image.source.edge(first.source as usize)?;
            require(actual.walk == incidence.walk_number(source.walk)?
                && actual.left_component == incidence.component_number(source.left_component)?
                && actual.right_component == incidence.component_number(source.right_component)?)?;
            let record = image.data.raw_record(image.data.shape.points + first.source as usize)?;
            let target = output.raw_record(output.shape.points + id)?;
            same_words(record.get(6..).ok_or_else(rejected)?, target.get(6..).ok_or_else(rejected)?, cancel)?;
            let expected_next = *self.blocks.as_slice().get(actual.successor).ok_or_else(rejected)?;
            require(expected_next.first == end.next)?;

            let mut atom_id = block.first;
            loop {
                observe(cancel)?;
                let slot = used.as_mut_slice().get_mut(atom_id as usize).ok_or_else(rejected)?;
                require(*slot == 0)?;
                *slot = 1;
                covered += 1;
                let atom = atoms.get(atom_id)?;
                let carried = image.data.edge(atom.source as usize)?;
                require(carried.walk == source.walk && carried.left_component == source.left_component
                    && carried.right_component == source.right_component
                    && same_carrier(carried.geometry, actual.geometry, cancel)?
                    && same_direction(carried.geometry, actual.geometry))?;
                if atom_id == block.last { break; }
                require(points.stable(atom.ends[1])?.is_none() && atoms.get(atom.next)?.ends[0] == atom.ends[1])?;
                atom_id = atom.next;
            }

            if let Some(previous) = previous {
                require(keys.edges([&previous, &actual], [previous.endpoints, actual.endpoints])? == Ordering::Less)?;
            }
            previous = Some(actual);
        }
        require(covered == atoms.len())
    }
}

fn geometry<'a>(
    image: &CheckedImage<'a>, points: &Points<'_, '_>, atoms: &Atoms<'_>, block: Block,
) -> Result<PublishedRegionEdge<'a>> {
    let first = atoms.get(block.first)?;
    let last = atoms.get(block.last)?;
    let mut edge = image.data.edge(first.source as usize)?;
    edge.endpoints = [points.stable(first.ends[0])?.ok_or_else(rejected)? as usize,
        points.stable(last.ends[1])?.ok_or_else(rejected)? as usize];
    Ok(edge)
}

fn same_direction(a: super::super::PublishedRegionGeometry<'_>, b: super::super::PublishedRegionGeometry<'_>) -> bool {
    use super::super::PublishedRegionGeometry::{Arc, Segment};
    match (a, b) {
        (Segment { .. }, Segment { .. }) => true,
        (Arc { direction: a, .. }, Arc { direction: b, .. }) => discriminant(&a) == discriminant(&b),
        _ => false,
    }
}
