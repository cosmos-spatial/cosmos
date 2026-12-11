//! 从冻结成品反解矩形，核对稳定编号、几何及标签。这里不借候选边或行摘要。

use super::source::{point, rational};
use crate::{PublishedRegionGeometry, error::{capacity_error, observe, rejected, require}, publication::payload::Payload};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_region_boundary::{RegionComponentKind::{Exterior, Interior}, orthogonal_strips::Bounds, window_clip::ClipRational as Q};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};

/// @brief 将实际冻结游走一一还原为逆时针矩形并检查整个规范目录。
/// @pre 每个待接受分量必须有四条边、唯一外部及一个材料内部分量。
/// @post 成品表以精确闭盒排序且无重复；覆盖由调用方另以实际输入证明。
/// @complexity R 为结果游走数。时间 O(R log(R+1))，独占暂存 O(R)。
pub(super) fn verify<'a>(
    data: &Payload<'_>, ledger: &'a ResourceLedger, cancel: CancellationToken<'_>,
) -> Result<BudgetedScratch<'a, Bounds>> {
    data.verify_directory()?;
    let shape = data.shape;
    let count = shape.walks.checked_mul(4).ok_or_else(capacity_error)?;
    require(shape.points == count && shape.edges == count
        && shape.components == shape.walks.checked_add(1).ok_or_else(capacity_error)?)?;
    let mut points = BudgetedScratch::try_allocate(ledger, shape.points)?;
    for id in 0..shape.points {
        observe(cancel)?;
        let p = point(data.point(id)?).ok_or_else(rejected)?;
        require(points.as_slice().last().is_none_or(|prev| *prev < p))?;
        points.push(p)?;
    }
    let exterior = data.component(0)?;
    require(exterior.kind == Exterior && exterior.member_count() == shape.edges)?;
    let mut previous = None;
    for id in 0..shape.edges {
        observe(cancel)?;
        let row = data.edge(id)?;
        let [a, b] = endpoints(points.as_slice(), row.endpoints)?;
        let coefficients = line(row.geometry, a, b)?;
        let key = (coefficients, a, b);
        require(exterior.member(id) == Some(id) && row.right_component == 0
            && previous.is_none_or(|prev| prev < key))?;
        previous = Some(key);
    }
    let mut rectangles = BudgetedScratch::try_allocate(ledger, shape.walks)?;
    let mut previous_walk = None;
    for id in 0..shape.walks {
        observe(cancel)?;
        let walk = data.walk(id)?;
        require(walk.edge_count() == 4 && walk.left_component == id + 1)?;
        let material = data.component(id + 1)?;
        require(material.kind == Interior && material.member_count() == 1 && material.member(0) == Some(id))?;
        let mut ids = [0; 4];
        for (slot, value) in ids.iter_mut().zip(walk.edges()) { *slot = value; }
        require(previous_walk.is_none_or(|prev| prev < ids[0]) && ids[1..].iter().all(|&e| ids[0] < e))?;
        previous_walk = Some(ids[0]);
        rectangles.push(rectangle(data, id, ids, points.as_slice())?)?;
    }
    cosmos_intersection::try_sort(rectangles.as_mut_slice(), |a, b| {
        observe(cancel)?;
        Ok(a.cmp(b))
    })?;
    let mut previous = None;
    for &r in rectangles.as_slice() {
        observe(cancel)?;
        require(previous.is_none_or(|p| p < r))?;
        previous = Some(r);
    }
    Ok(rectangles)
}

fn rectangle(data: &Payload<'_>, walk: usize, ids: [usize; 4], points: &[[Q; 2]]) -> Result<Bounds> {
    let mut vertices = [[Q::ZERO; 2]; 4];
    let mut previous_end = None;
    let mut first = 0;
    for i in 0..4 {
        let edge = data.edge(ids[i])?;
        let [origin, destination] = edge.endpoints;
        require(edge.walk == walk && edge.left_component == walk + 1
            && edge.successor == ids[(i + 1) % 4] && previous_end.is_none_or(|p| p == origin))?;
        previous_end = Some(destination);
        vertices[i] = *points.get(origin).ok_or_else(rejected)?;
        if vertices[i] < vertices[first] { first = i; }
        if i == 3 { require(Some(data.edge(ids[0])?.endpoints[0]) == previous_end)?; }
    }
    vertices.rotate_left(first);
    let [[l, b], [r, bottom], [right, t], [left, top]] = vertices;
    require(l < r && b < t && b == bottom && r == right && l == left && t == top)?;
    Ok([[l, r], [b, t]])
}

fn endpoints(points: &[[Q; 2]], [a, b]: [usize; 2]) -> Result<[[Q; 2]; 2]> {
    Ok([*points.get(a).ok_or_else(rejected)?, *points.get(b).ok_or_else(rejected)?])
}

fn line(actual: PublishedRegionGeometry<'_>, [x, y]: [Q; 2], [u, v]: [Q; 2]) -> Result<[i64; 3]> {
    let PublishedRegionGeometry::Segment { a, b, c } = actual else { return Err(rejected()); };
    let [Some(a), Some(b), Some(c)] = [rational(a), rational(b), rational(c)] else { return Err(rejected()); };
    let one = Q::new(1, 1).ok_or_else(rejected)?;
    if x == u && y != v {
        require(a == one && b == Q::ZERO && Q::ZERO.sub(x) == Some(c))?;
        let [p, q] = x.parts();
        Ok([q, 0, p.checked_neg().ok_or_else(rejected)?])
    } else {
        require(y == v && x != u && a == Q::ZERO && b == one && Q::ZERO.sub(y) == Some(c))?;
        let [p, q] = y.parts();
        Ok([0, q, p.checked_neg().ok_or_else(rejected)?])
    }
}
