use crate::{arena::Arena, geometry::orientation, mismatch, observe};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_pointset_checker::Point;

/// @brief 沿端点扇区定位射线进入的第一面，再从相邻三角沿原段走到目标端。
/// @return 已存在的有向边，或按交点先后递交的横穿边。经过第三个顶点不能隐式分段。
pub(super) fn walk(
    arena: &Arena<'_>, points: &[Point], anchor: &[u32], [from, to]: [u32; 2], mut crossed: impl FnMut(u32) -> Result<()>,
    cancel: CancellationToken<'_>,
) -> Result<Option<u32>> {
    let a = points[from as usize];
    let b = points[to as usize];
    let first = anchor[from as usize];
    let mut ray = first;
    let mut first_crossing = None;
    loop {
        observe(cancel)?;
        let u = arena.dst(ray);
        if u == to { return Ok(Some(ray)); }
        if on_interior(a, b, points[u as usize]) { return Err(mismatch()); }
        if let Some([edge, following, _]) = finite_face(arena, points, ray) {
            let v = arena.dst(following);
            if crosses(a, b, points[arena.dst(edge) as usize], points[v as usize]) {
                first_crossing = Some(following);
            }
        }
        ray = arena.onext(ray);
        if ray == first { break; }
    }
    let mut crossing = first_crossing.ok_or_else(mismatch)?;
    loop {
        observe(cancel)?;
        crossed(crossing)?;
        let [_, e, f] = finite_face(arena, points, Arena::sym(crossing)).ok_or_else(mismatch)?;
        let v = arena.dst(e);
        if v == to { return Ok(None); }
        if on_interior(a, b, points[v as usize]) { return Err(mismatch()); }
        crossing = if crosses(a, b, points[arena.org(e) as usize], points[v as usize]) { e }
            else if crosses(a, b, points[v as usize], points[arena.dst(f) as usize]) { f }
            else { return Err(mismatch()); };
    }
}

pub(super) fn finite_face(arena: &Arena<'_>, points: &[Point], edge: u32) -> Option<[u32; 3]> {
    let b = arena.lnext(edge);
    let c = arena.lnext(b);
    if arena.lnext(c) != edge { return None; }
    let [p, q, r] = [edge, b, c].map(|e| points[arena.org(e) as usize]);
    (orientation(p,q,r) > 0).then_some([edge,b,c])
}

pub(super) fn crosses(a: Point, b: Point, c: Point, d: Point) -> bool {
    let opposite = |u: i128, v: i128| u != 0 && v != 0 && (u > 0) != (v > 0);
    opposite(orientation(a,b,c), orientation(a,b,d)) && opposite(orientation(c,d,a), orientation(c,d,b))
}

fn on_interior(a: Point, b: Point, c: Point) -> bool {
    c != a && c != b && orientation(a,b,c) == 0 && a.x().min(b.x()) <= c.x() && c.x() <= a.x().max(b.x())
        && a.y().min(b.y()) <= c.y() && c.y() <= a.y().max(b.y())
}
