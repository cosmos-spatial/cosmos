use super::{
    atoms::Atoms, draft::CheckedImage, edges::Edges, points::{NONE, Points, number},
    super::payload::Payload,
};
use crate::error::{capacity_error, observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::try_sort;
use cosmos_region_boundary::RegionComponentKind::{self, Exterior, Hole, Interior};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

#[derive(Clone, Copy)]
pub(super) struct Walk {
    pub(super) first: usize,
    pub(super) count: usize,
    pub(super) left: usize,
}

#[derive(Clone, Copy)]
struct Component {
    source: usize,
    kind: RegionComponentKind,
    first: u32,
    offset: usize,
    count: usize,
}

pub(super) struct Incidence<'l> {
    walks: BudgetedScratch<'l, Walk>,
    walk_inverse: BudgetedScratch<'l, u32>,
    components: BudgetedScratch<'l, Component>,
    component_inverse: BudgetedScratch<'l, u32>,
    members: BudgetedScratch<'l, u32>,
}

impl<'l> Incidence<'l> {
    /// 重定规范走起点和分量号。走的首边与同类分量的首成员互斥，
    /// 因而首项足以比较完整循环键和分量键。时间 O(E+W+C log(C+1))，槽 O(E+W+C)。
    pub(super) fn build(
        image: &CheckedImage<'_>, points: &Points<'_, '_>, atoms: &Atoms<'_>, edges: &Edges<'_>,
        ledger: &'l ResourceLedger, cancel: CancellationToken<'_>,
    ) -> Result<Self> {
        let source = image.source;
        let mut walk_inverse = BudgetedScratch::try_allocate_filled(ledger, source.shape.walks, NONE, cancel)?;
        let mut walks = BudgetedScratch::<Walk>::try_allocate(ledger, source.shape.walks)?;
        for id in 0..edges.len() {
            observe(cancel)?;
            let edge = edges.edge(id, image, points, atoms)?;
            let prior = &mut walk_inverse.as_mut_slice()[edge.walk];
            if *prior == NONE {
                *prior = number(walks.as_slice().len())?;
                walks.push(Walk { first: id, count: 1, left: edge.left_component })?;
            } else {
                let walk = &mut walks.as_mut_slice()[*prior as usize];
                require(walk.left == edge.left_component)?;
                walk.count += 1;
            }
        }
        require(walks.as_slice().len() == source.shape.walks)?;
        let mut components = BudgetedScratch::try_allocate(ledger, source.shape.components)?;
        for id in 0..source.shape.components {
            observe(cancel)?;
            components.push(Component {
                source: id, kind: source.component(id)?.kind, first: NONE, offset: 0, count: 0,
            })?;
        }
        for (id, walk) in walks.as_slice().iter().enumerate() {
            observe(cancel)?;
            let row = &mut components.as_mut_slice()[walk.left];
            require(row.kind == Interior)?;
            count(row, id)?;
        }
        for id in 0..edges.len() {
            observe(cancel)?;
            let edge = edges.edge(id, image, points, atoms)?;
            let row = &mut components.as_mut_slice()[edge.right_component];
            require(row.kind != Interior)?;
            count(row, id)?;
        }
        try_sort(components.as_mut_slice(), |a, b| {
            observe(cancel)?;
            Ok((order(a.kind), a.first).cmp(&(order(b.kind), b.first)))
        })?;

        let mut component_inverse = BudgetedScratch::try_allocate_filled(ledger, source.shape.components, NONE, cancel)?;
        let mut total = 0usize;
        for (id, row) in components.as_mut_slice().iter_mut().enumerate() {
            observe(cancel)?;
            require((row.kind == Exterior) == (id == 0) && (row.kind == Exterior || row.count > 0))?;
            component_inverse.as_mut_slice()[row.source] = number(id)?;
            row.offset = total;
            total = total.checked_add(row.count).ok_or_else(capacity_error)?;
        }
        let mut members = BudgetedScratch::try_allocate_filled(ledger, total, NONE, cancel)?;
        let mut cursor = BudgetedScratch::try_allocate_filled(ledger, source.shape.components, 0u32, cancel)?;
        let mut insert = |source: usize, member: usize| {
            let id = component_inverse.as_slice()[source] as usize;
            let row = &components.as_slice()[id];
            let next = &mut cursor.as_mut_slice()[id];
            require((*next as usize) < row.count)?;
            members.as_mut_slice()[row.offset + *next as usize] = number(member)?;
            *next += 1;
            Ok(())
        };
        for (id, walk) in walks.as_mut_slice().iter_mut().enumerate() {
            observe(cancel)?;
            insert(walk.left, id)?;
            walk.left = component_inverse.as_slice()[walk.left] as usize;
        }
        for id in 0..edges.len() {
            observe(cancel)?;
            let edge = edges.edge(id, image, points, atoms)?;
            insert(edge.right_component, id)?;
        }
        Ok(Self { walks, walk_inverse, components, component_inverse, members })
    }

    pub(super) fn walks(&self) -> &[Walk] { self.walks.as_slice() }

    pub(super) fn component_count(&self) -> usize { self.components.as_slice().len() }

    pub(super) fn walk_number(&self, source: usize) -> Result<usize> { inverse(self.walk_inverse.as_slice(), source) }

    pub(super) fn component_number(&self, source: usize) -> Result<usize> { inverse(self.component_inverse.as_slice(), source) }

    pub(super) fn component(&self, index: usize) -> Result<(usize, &[u32])> {
        let row = self.components.as_slice().get(index).ok_or_else(rejected)?;
        let members = self.members.as_slice().get(row.offset..row.offset + row.count).ok_or_else(rejected)?;
        Ok((order(row.kind) as usize, members))
    }

    /// 检查实际冻结闭走及分量，成员的类别、唯一性和总数共同验证完整覆盖。
    /// 不使用生产的成员列表，按实际边的后继、左/右归属重新核对。
    pub(super) fn check(&self, source: &Payload<'_>, target: &Payload<'_>, cancel: CancellationToken<'_>) -> Result<()> {
        let shape = target.shape;
        require(shape.walks == source.shape.walks && shape.components == source.shape.components)?;
        let mut visited = 0usize;
        let mut prev = None;
        for w in 0..shape.walks {
            observe(cancel)?;
            let walk = target.walk(w)?;
            let first = walk.edge(0).ok_or_else(rejected)?;
            require(prev.is_none_or(|prev| prev < first))?;
            require(target.component(walk.left_component)?.kind == Interior)?;
            for (position, id) in walk.edges().enumerate() {
                observe(cancel)?;
                let edge = target.edge(id)?;
                let next = walk.edge(position + 1).unwrap_or(first);
                require((position == 0 || id > first) && edge.walk == w && edge.successor == next
                    && edge.left_component == walk.left_component)?;
                visited = visited.checked_add(1).ok_or_else(capacity_error)?;
                require(visited <= shape.edges)?;
            }
            prev = Some(first);
        }
        require(visited == shape.edges)?;
        for (source_id, &target_id) in self.component_inverse.as_slice().iter().enumerate() {
            observe(cancel)?;
            require(source.component(source_id)?.kind == target.component(target_id as usize)?.kind
                && (source_id == 0) == (target_id == 0))?;
        }
        self.check_components(target, cancel)
    }

    fn check_components(&self, target: &Payload<'_>, cancel: CancellationToken<'_>) -> Result<()> {
        let [mut walks, mut edges] = [0usize; 2];
        let mut previous = None;
        for id in 0..target.shape.components {
            observe(cancel)?;
            let row = target.component(id)?;
            require((row.kind == Exterior && id == 0) || (row.kind != Exterior && id != 0 && row.member_count() > 0))?;
            let key = (order(row.kind), row.member(0).unwrap_or(usize::MAX));
            require(previous.is_none_or(|p| p < key))?;
            previous = Some(key);
            let mut last = None;
            for member in row.members() {
                observe(cancel)?;
                require(last.is_none_or(|prior| prior < member))?;
                if row.kind == Interior {
                    require(target.walk(member)?.left_component == id)?;
                    walks = walks.checked_add(1).ok_or_else(capacity_error)?;
                } else {
                    require(target.edge(member)?.right_component == id)?;
                    edges = edges.checked_add(1).ok_or_else(capacity_error)?;
                }
                require(walks <= target.shape.walks && edges <= target.shape.edges)?;
                last = Some(member);
            }
        }
        require(walks == target.shape.walks && edges == target.shape.edges)
    }
}

fn inverse(order: &[u32], source: usize) -> Result<usize> {
    let id = *order.get(source).ok_or_else(rejected)?;
    require(id != NONE)?;
    Ok(id as usize)
}

fn count(row: &mut Component, member: usize) -> Result<()> {
    row.first = row.first.min(number(member)?);
    row.count = row.count.checked_add(1).ok_or_else(capacity_error)?;
    Ok(())
}

fn order(kind: RegionComponentKind) -> u8 {
    match kind { Exterior => 0, Interior => 1, Hole => 2 }
}
