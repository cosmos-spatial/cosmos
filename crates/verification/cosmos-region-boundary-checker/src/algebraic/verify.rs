use super::{AlgebraicBoundaryPiece, AlgebraicCoordinate, AlgebraicPoint, payload::Payload};
use crate::error::{observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::ArcDirection;
use cosmos_pointset_checker::Point;

/// @brief 从原环独立核验规范词覆盖，并按几何关联式核验实际可读曲段。
/// @pre 点在 P0 坐标域内，原始出现数已准入至多一千万。
/// @post 判定通过时词序恰覆盖规范极点，公开边界为完整同向闭合切线与解析弧。
/// @complexity N 个输入点与 M 个极点用 O(N+M) 时间及 O(1) 辅助空间。
pub(super) fn verify(data: Payload<'_>, source: &[Point], cancel: CancellationToken<'_>) -> Result<()> {
    let count = visit_convex_source(source, cancel, |rank, point| {
        require(data.vertex(rank) == Some([point.x(), point.y()]))
    })?;
    require(count == data.vertices.len())?;
    verify_boundary(data, cancel)
}

/// 独立验证原环的单圈凸性，按逆时针提供每个严格角点。
pub(super) fn visit_convex_source(
    source: &[Point], cancel: CancellationToken<'_>, mut visit: impl FnMut(usize, Point) -> Result<()>,
) -> Result<usize> {
    require(source.len() >= 3)?;
    let mut area = 0i128;
    let mut low = 0;
    let mut high = 0;
    for (i, &point) in source.iter().enumerate() {
        observe(cancel)?;
        let next = source[(i + 1) % source.len()];
        area += i128::from(point.x()) * i128::from(next.y())
            - i128::from(point.y()) * i128::from(next.x());
        if key(point) < key(source[low]) { low = i; }
        if key(point) > key(source[high]) { high = i; }
    }
    require(area != 0 && low != high)?;
    let advance = |index: usize| {
        if area > 0 { (index + 1) % source.len() }
        else { (index + source.len() - 1) % source.len() }
    };
    let mut rank = 0;
    let mut lower = true;
    let mut previous = if area > 0 { (low + source.len() - 1) % source.len() }
        else { (low + 1) % source.len() };
    let mut current = low;
    for _ in source {
        observe(cancel)?;
        if current == high { lower = false; }
        let next = advance(current);
        let [a, b, c] = [source[previous], source[current], source[next]];
        // 字典序在有限输入上等价于沿 x+εy 的严格线性排序。两条链在投影域上
        // 分别凸、凹，核对逐转角后必位于极点弦的两侧。非零面积排除两链重合；
        // 因此链只能在两个极点相接，星形和多绕无法满足此条件。
        require(if lower { key(b) < key(c) } else { key(b) > key(c) })?;
        let turn = cross(diff(a, b), diff(b, c));
        require(turn >= 0 && ((current != low && current != high) || turn > 0))?;
        if turn > 0 {
            visit(rank, b)?;
            rank += 1;
        }
        (previous, current) = (current, next);
    }
    require(!lower && current == low && rank >= 3)?;
    Ok(rank)
}

fn verify_boundary(data: Payload<'_>, cancel: CancellationToken<'_>) -> Result<()> {
    let stride = if data.radius == 0 { 1 } else { 2 };
    for i in 0..data.vertices.len() {
        observe(cancel)?;
        let next = (i + 1) % data.vertices.len();
        let a = data.vertex(i).ok_or_else(rejected)?;
        let b = data.vertex(next).ok_or_else(rejected)?;
        let (outward, ends) = verify_segment(data, stride * i, [a, b])?;
        if data.radius == 0 { continue; }
        let (next_outward, following) = verify_segment(data, stride * next, [
            b, data.vertex((next + 1) % data.vertices.len()).ok_or_else(rejected)?,
        ])?;
        let Some(AlgebraicBoundaryPiece::Arc(arc)) = data.piece(stride * i + 1)
        else { return Err(rejected()); };
        let [start, end] = arc.endpoints();
        require(point_matches(arc.center(), b, [0, 0], 1)
            && integer(arc.radius()) == Some(i64::from(data.radius))
            && matches!(arc.direction(), ArcDirection::Counterclockwise)
            && cross(outward, next_outward) > 0
            && same_point(start, ends[1]) && same_point(end, following[0]))?;
    }
    Ok(())
}

fn verify_segment(
    data: Payload<'_>, index: usize, [a, b]: [[i32; 2]; 2],
) -> Result<([i64; 2], [AlgebraicPoint; 2])> {
    let Some(AlgebraicBoundaryPiece::Segment(segment)) = data.piece(index)
    else { return Err(rejected()); };
    let [Some(nx), Some(ny)] = segment.normal().map(integer) else { return Err(rejected()); };
    let endpoints = segment.endpoints();
    let edge = [i64::from(b[0]) - i64::from(a[0]), i64::from(b[1]) - i64::from(a[1])];
    let n = [nx, ny];
    let length = dot(edge, edge);
    // n 与边垂直且是指向外部、等长的法向。随后代入两端及载线，切点等长且
    // 与圆心共法向。相邻外法向正转给出所需的唯一小于 π 的逆时针弧。
    require(length > 0 && dot(edge, n) == 0 && cross(n, edge) == length)?;
    let d = u64::try_from(length).map_err(|_| rejected())?;
    let r = i128::from(data.radius);
    let support = i64::try_from(dot(n, a.map(i64::from))).map_err(|_| rejected())?;
    require(scalar_matches(segment.offset(), support, r * length, d))?;
    let displacement = n.map(|v| r * i128::from(v));
    require(point_matches(endpoints[0], a, displacement, d)
        && point_matches(endpoints[1], b, displacement, d))?;
    Ok((n, endpoints))
}

fn point_matches(p: AlgebraicPoint, base: [i32; 2], shift: [i128; 2], d: u64) -> bool {
    let [x, y] = p.coordinates();
    scalar_matches(x, i64::from(base[0]), shift[0], d)
        && scalar_matches(y, i64::from(base[1]), shift[1], d)
}

fn scalar_matches(value: AlgebraicCoordinate, base: i64, shift: i128, d: u64) -> bool {
    value.radical_quotient() == Some((base, shift, if shift == 0 { 1 } else { d }))
}

fn integer(value: AlgebraicCoordinate) -> Option<i64> {
    let (base, numerator, radicand) = value.radical_quotient()?;
    (numerator == 0 && radicand == 1).then_some(base)
}

fn same_point(a: AlgebraicPoint, b: AlgebraicPoint) -> bool {
    a.coordinates().into_iter().zip(b.coordinates()).all(|(a, b)| {
        a.radical_quotient().is_some_and(|a| Some(a) == b.radical_quotient())
    })
}

fn key(p: Point) -> (i32, i32) { (p.x(), p.y()) }

fn diff(a: Point, b: Point) -> [i64; 2] {
    [i64::from(b.x()) - i64::from(a.x()), i64::from(b.y()) - i64::from(a.y())]
}

fn dot([a, b]: [i64; 2], [c, d]: [i64; 2]) -> i128 {
    i128::from(a) * i128::from(c) + i128::from(b) * i128::from(d)
}

fn cross([a, b]: [i64; 2], [c, d]: [i64; 2]) -> i128 {
    i128::from(a) * i128::from(d) - i128::from(b) * i128::from(c)
}
