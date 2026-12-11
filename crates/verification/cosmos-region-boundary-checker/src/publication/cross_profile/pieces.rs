use cosmos_foundation::Result;
use cosmos_region_boundary::{cross_profile::{BoundaryEdge, Curve}, window_clip::ClipRational as Q};

/// 冻结解析边的一段单调开投影。0/1 为外边下/上侧，2/3 为孔侧下/上侧。
#[derive(Clone, Copy)]
pub(super) struct Piece {
    pub range: [Q; 2],
    pub axis: Q,
    pub curve: Curve,
    pub lane: usize,
    pub components: [usize; 2],
}

/// 按真实有向解析载体将冻结边投影成至多三段。穿过极值的长弧按方向显式过轴。
pub(super) fn visit(edge: BoundaryEdge, components: [usize; 2], mut emit: impl FnMut(Piece) -> Result<()>) -> Result<bool> {
    let [a, b] = edge.vertices;
    if a.axis != b.axis || [a, b].into_iter().any(|p| edge.curve.height(p.axis, p.x) != Some(p.depth)
        || (p.side == 0) != (p.depth == Q::ZERO) || p.depth < Q::ZERO || p.side.abs() > 1) { return Ok(false); }
    let mut piece = |start: Q, end: Q, top: bool| {
        let forward = start < end;
        let lane = usize::from(top) + 2 * usize::from(top == forward);
        emit(Piece { range: [start.min(end), end.max(start)], axis: a.axis, curve: edge.curve, lane, components })
    };
    let Curve::Circle([h, axis, r2]) = edge.curve else {
        if a.side == 0 || a.side != b.side || a.x == b.x { return Ok(false); }
        piece(a.x, b.x, a.side > 0)?;
        return Ok(true);
    };
    let Some(radius) = r2.square_root() else { return Ok(false); };
    let (Some(left), Some(right)) = (h.sub(radius), h.add(radius)) else { return Ok(false); };
    if axis != a.axis || radius <= Q::ZERO { return Ok(false); }
    let follows_top = |x| (x > h) != edge.clockwise;
    let mut top = if a.side == 0 { follows_top(a.x) } else { a.side > 0 };
    let target_top = if b.side == 0 { !follows_top(b.x) } else { b.side > 0 };
    let mut start = a.x;
    for _ in 0..3 {
        let forward = top == edge.clockwise;
        if top == target_top && ((forward && start < b.x) || (!forward && b.x < start)) {
            piece(start, b.x, top)?;
            return Ok(true);
        }
        let end = if forward { right } else { left };
        if start == end { return Ok(false); }
        piece(start, end, top)?;
        start = end;
        top = !top;
    }
    Ok(false)
}
