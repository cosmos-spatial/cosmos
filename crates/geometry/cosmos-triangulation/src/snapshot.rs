use crate::{NONE, arena::Arena, candidate::{Candidate, CandidateEdge, CandidateTriangle, MeshDimension, TriangulationCost}, invariant, observe};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_pointset_checker::Point;
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

/// @brief 按原图半边的左环，以线性遍历枚举实际有限三角形及对应边号。
/// @pre 外部半边是凸包一条边的逆时针反向，即它的左面无界。
pub(super) fn export<'l>(
    ledger: &'l ResourceLedger, points: BudgetedScratch<'l, Point>, arena: &Arena<'_>,
    exterior: u32, mut cost: TriangulationCost, cancel: CancellationToken<'_>,
) -> Result<Candidate<'l>> {
    let mut mapping = BudgetedScratch::try_allocate_filled(ledger, arena.slots(), NONE, cancel)?;
    let mut edges = BudgetedScratch::try_allocate(ledger, arena.live)?;
    for slot in 0..arena.slots() {
        observe(cancel)?;
        if arena.active(slot) {
            let half = Arena::edge(slot);
            mapping.as_mut_slice()[slot] = edges.as_slice().len() as u32;
            let (source, material_left) = arena.constraint(half);
            edges.push(CandidateEdge { vertices: [arena.org(half), arena.dst(half)], faces: [NONE; 2], source, material_left })?;
        }
    }
    let mut marked = BudgetedScratch::try_allocate_filled(ledger, 2 * arena.slots(), 0u8, cancel)?;
    let mut outside = exterior;
    loop {
        observe(cancel)?;
        let mark = &mut marked.as_mut_slice()[port(outside)];
        if *mark != 0 { return Err(invariant()); }
        *mark = 1;
        outside = arena.lnext(outside);
        if outside == exterior { break; }
    }
    let mut triangles = BudgetedScratch::try_allocate(ledger, 2 * points.as_slice().len())?;
    for slot in 0..arena.slots() {
        observe(cancel)?;
        if !arena.active(slot) { continue; }
        for a in [Arena::edge(slot), Arena::sym(Arena::edge(slot))] {
            if marked.as_slice()[port(a)] != 0 { continue; }
            let b = arena.lnext(a);
            let c = arena.lnext(b);
            if a == b || b == c || c == a || arena.lnext(c) != a { return Err(invariant()); }
            let halves = [a, b, c];
            let triangle_edges = halves.map(|half| mapping.as_slice()[Arena::slot(half)]);
            for (half, edge) in halves.into_iter().zip(triangle_edges) {
                let mark = &mut marked.as_mut_slice()[port(half)];
                if *mark != 0 { return Err(invariant()); }
                *mark = 1;
                edges.as_mut_slice()[edge as usize].faces[side(half)] = triangles.as_slice().len() as u32;
            }
            triangles.push(CandidateTriangle { vertices: halves.map(|half| arena.org(half)), edges: triangle_edges, material: true })?;
        }
    }
    cost.edge_creations = arena.created;
    cost.edge_removals = arena.removed;
    cost.edge_slots = arena.slots() as u64;
    Ok(Candidate { dimension: MeshDimension::Area, points, edges, triangles, cost })
}

fn side(edge: u32) -> usize { ((edge >> 1) & 1) as usize }
fn port(edge: u32) -> usize { Arena::slot(edge) * 2 + side(edge) }
