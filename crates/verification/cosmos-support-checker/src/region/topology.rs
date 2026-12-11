use super::{Geometry, Skeleton, union_find::UnionFind};
use crate::{
    error::{observe, rejected, require},
};
use cosmos_foundation::{CancellationToken, Result};
use core::cmp::Ordering::Less;

pub(super) const EMPTY: u64 = u64::MAX;

/// @brief 核对完整真实 germ 环、左右后继和覆盖全部半边的周期。
/// @pre 同批几何及极值细分已独立核对。
/// @post 每条半边唯一登记于实际起点，T 为精确环序的置换，并与候选周期一一对应。
/// @complexity V 顶点、H 半边，O((V+H)L³) 时间，H 个标志槽，无递归。
pub(super) fn verify_cycles(
    geom: &mut Geometry<'_, '_, '_, '_, '_, '_, '_>,
    marks: &mut [u64],
    affine: &mut [u32],
) -> Result<()> {
    let s = geom.skeleton;
    let cancel = geom.numbers.cancel;
    let rotation = s.rotation();
    let events = rotation.events();
    clear(marks, cancel)?;
    for vertex in 0..s.vertex_count() {
        observe(cancel)?;
        if vertex < events.point_count() {
            // 子边范围已经核过，原半边仍须先核域，细分视图才能据此访问范围。
            for &half in rotation.outgoing(vertex).ok_or_else(rejected)? {
                observe(cancel)?;
                require(half < rotation.half_edge_count() && half / 2 < events.edge_count())?;
            }
        }
        let p = s.point(vertex).ok_or_else(rejected)?;
        let point = geom.numbers.predicates.refined_point_view(&p)?;
        let point = point.point();
        let mut outgoing = s.outgoing(vertex).ok_or_else(rejected)?;
        let first = outgoing.next().ok_or_else(rejected)?;
        mark(outgoing_half(s, first, vertex)?, marks)?;
        let mut previous = first;
        for half in outgoing {
            observe(cancel)?;
            mark(outgoing_half(s, half, vertex)?, marks)?;
            require(
                geom.numbers.predicates.germs(
                    point,
                    geom.germ(previous)?,
                    geom.germ(half)?,
                    affine,
                )? == Less,
            )?;
            verify_step(s, half, previous)?;
            previous = half;
        }
        verify_step(s, first, previous)?;
    }
    verify_marks(marks, cancel)?;
    clear(marks, cancel)?;
    for cycle in 0..s.cycle_count() {
        observe(cancel)?;
        let mut items = s.boundary_cycle(cycle).ok_or_else(rejected)?;
        let first = items.next().ok_or_else(rejected)?;
        let mut previous = first;
        for half in core::iter::once(first).chain(items) {
            observe(cancel)?;
            mark(half, marks)?;
            let row = s.half_edge(half).ok_or_else(rejected)?;
            require(row.left_cycle == cycle)?;
            if half != first {
                require(s.half_edge(previous).ok_or_else(rejected)?.left_next == half)?;
            }
            previous = half;
        }
        require(s.half_edge(previous).ok_or_else(rejected)?.left_next == first)?;
    }
    verify_marks(marks, cancel)
}

fn outgoing_half(s: &Skeleton<'_, '_, '_, '_>, half: usize, vertex: usize) -> Result<usize> {
    let row = s.half_edge(half).ok_or_else(rejected)?;
    require(row.endpoints[0] == vertex)?;
    Ok(half)
}

fn verify_step(s: &Skeleton<'_, '_, '_, '_>, outgoing: usize, predecessor: usize) -> Result<()> {
    let incoming = s.half_edge(outgoing ^ 1).ok_or_else(rejected)?;
    let other = s.half_edge(predecessor ^ 1).ok_or_else(rejected)?;
    require(incoming.left_next == predecessor && other.right_next == outgoing)
}

pub(super) fn clear(marks: &mut [u64], cancel: CancellationToken<'_>) -> Result<()> {
    for slot in marks {
        observe(cancel)?;
        *slot = EMPTY;
    }
    Ok(())
}

fn mark(half: usize, marks: &mut [u64]) -> Result<()> {
    let slot = marks.get_mut(half).ok_or_else(rejected)?;
    require(*slot == EMPTY)?;
    *slot = 1;
    Ok(())
}

fn verify_marks(marks: &[u64], cancel: CancellationToken<'_>) -> Result<()> {
    for &slot in marks {
        observe(cancel)?;
        require(slot != EMPTY)?;
    }
    Ok(())
}

/// @brief 只按实际边端连通，并核候选分量编号、字典序首点和它的向西扇区。
/// @pre `vertices` 是实际精确顶点的无重复字典序，所有出边环及周期已通过核验。
/// @post 分量与候选编号双射，自身外部周期由向西扇区独立锚定。
/// @complexity V 点、E 边、D 为各分量最左点的总出度，时间 O((V+E)log(V+1)+D L³)。
pub(super) fn verify_components(
    geom: &mut Geometry<'_, '_, '_, '_, '_, '_, '_>,
    vertices: &[u64],
    parent: &mut [u64],
    weights: &mut [u64],
    root_labels: &mut [u64],
    label_roots: &mut [u64],
) -> Result<()> {
    let s = geom.skeleton;
    let cancel = geom.numbers.cancel;
    let mut groups = UnionFind::new(parent, weights, cancel)?;
    for half in (0..s.half_edge_count()).step_by(2) {
        observe(cancel)?;
        let [l, r] = s.half_edge(half).ok_or_else(rejected)?.endpoints;
        groups.join(l, r);
    }
    clear(root_labels, cancel)?;
    clear(label_roots, cancel)?;
    for &vertex in vertices {
        observe(cancel)?;
        let vertex = vertex as usize;
        let component = s.component_of_vertex(vertex).ok_or_else(rejected)?;
        let existing = s.components().get(component).ok_or_else(rejected)?;
        let root = groups.root(vertex);
        let label_root = &mut label_roots[component];
        if root_labels[root] == EMPTY && *label_root == EMPTY {
            root_labels[root] = component as u64;
            *label_root = root as u64;
            require(existing.leftmost_vertex == vertex)?;
            let west = west_half(geom, vertex)?;
            require(s.half_edge(west).ok_or_else(rejected)?.left_cycle == existing.exterior_cycle)?;
        } else {
            require(root_labels[root] == component as u64 && *label_root == root as u64)?;
        }
    }
    verify_marks(label_roots, cancel)
}

fn west_half(geom: &mut Geometry<'_, '_, '_, '_, '_, '_, '_>, vertex: usize) -> Result<usize> {
    let s = geom.skeleton;
    let p = s.point(vertex).ok_or_else(rejected)?;
    let point = geom.numbers.predicates.refined_point_view(&p)?;
    let point = point.point();
    let (mut last, mut upper) = (None, None);
    // 最左顶点不存在朝西的切向；最后的上半平面出边或回卷后的末边正临西向扇区。
    for half in s.outgoing(vertex).ok_or_else(rejected)? {
        observe(geom.numbers.cancel)?;
        let (carrier, direction) = geom.germ(half)?;
        if !geom
            .numbers
            .predicates
            .germ_in_lower_half(point, carrier, direction)?
        {
            upper = Some(half);
        }
        last = Some(half);
    }
    upper.or(last).ok_or_else(rejected)
}
