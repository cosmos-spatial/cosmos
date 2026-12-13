//! 线性真段的边界回到原片参数。只有内部孤点才会在奇数位读取局部坐标。

use super::{RouteDomain, RouteNearest, RouteNearestInterval, RouteParameter, RoutePiece};
use super::{RoutePosition, RouteVisit};
use crate::arc_profile::ArcClearanceParameter;
use crate::error::{capacity_error, rejected, require};
use crate::segment_profile::circular_nearest::directions::{Frame, delta, dot};
use crate::segment_profile::{ClearanceFeet, ClearanceParameter, ClearancePoint};
use cosmos_foundation::Result;
use cosmos_pointset_checker::Point;
use cosmos_region_boundary::{arc_profile::{CircularSource, Root}, segment_profile::Parameter};

/// 一次读取的借用。真段表在提交之前和公开读取时都按相同的边界解释。
#[derive(Clone, Copy)]
pub(super) struct View<'a> {
    pub pieces: &'a [RoutePiece],
    pub domain: RouteDomain,
    pub reference: Point,
    pub words: &'a [u64],
}

fn xy(p: Point) -> [i32; 2] { [p.x(), p.y()] }

pub(super) fn circular(piece: RoutePiece) -> Result<CircularSource> {
    match piece {
        RoutePiece::Arc(arc) => Ok(CircularSource::Arc(arc)),
        RoutePiece::Circle(circle) => Ok(CircularSource::Traversal(circle)),
        _ => Err(rejected()),
    }
}

fn endpoint(piece: RoutePiece, end: bool) -> Result<RouteParameter> {
    let t = match piece {
        RoutePiece::Line(_) => {
            return Ok(RouteParameter::Line(ClearanceParameter(Parameter::ratio(i128::from(end), 1))));
        }
        _ if !end => ArcClearanceParameter { chart: 0, root: Root::ratio(0, 1) },
        RoutePiece::Circle(_) => ArcClearanceParameter { chart: 3, root: Root::ratio(1, 1) },
        RoutePiece::Arc(_) => {
            let frame = Frame::new(circular(piece)?)?;
            frame.time(frame.end)
        }
    };
    Ok(RouteParameter::Circular(t))
}

/// 非静止直段只给严格内投影，圆片给完整一周内的参考射线，仍须核对实际弧域。
/// P0 差不超过 2×10⁹，点积及叉积幅值至多 8×10¹⁸。四分之一周轴端归前图。
pub(super) fn stationary(piece: RoutePiece, reference: Point) -> Result<Option<RouteParameter>> {
    if let RoutePiece::Line([a, b]) = piece {
        let v = delta(xy(b), xy(a));
        let n = dot(delta(xy(reference), xy(a)), v);
        let d = dot(v, v);
        return Ok((0 < n && n < d).then(|| {
            RouteParameter::Line(ClearanceParameter(Parameter::ratio(n, d)))
        }));
    }
    let frame = Frame::new(circular(piece)?)?;
    let ray = delta(xy(reference), frame.center);
    Ok((ray != [0, 0]).then(|| RouteParameter::Circular(frame.time(ray))))
}

fn interior(piece: RoutePiece, reference: Point) -> Result<RouteParameter> {
    stationary(piece, reference)?.ok_or_else(rejected)
}

pub(super) fn point(source: RoutePiece, parameter: RouteParameter) -> Result<ClearancePoint> {
    Ok(match (source, parameter) {
        (RoutePiece::Line(path), RouteParameter::Line(t)) => ClearancePoint::on_segment(path, t),
        (_, RouteParameter::Circular(t)) => ClearancePoint::on_circular(circular(source)?, t),
        _ => return Err(rejected()),
    })
}

impl View<'_> {
    /// 闭环的最后一个内部记号若是孤立点，首点必假，不能据末位单独判绕回。
    fn wraps(self) -> bool {
        self.domain == RouteDomain::Loop && self.words.first() == Some(&0)
            && self.words.last().is_some_and(|&b| b % 2 == 1 && b / 2 + 1 == self.pieces.len() as u64)
    }

    pub fn len(self) -> usize {
        self.words.len() / 2 - usize::from(self.words.len() >= 4 && self.wraps())
    }

    /// 每个真实顶点取出发参数，独立终点取末片尾参数。接头另保留到达位置。
    fn visit(self, id: u64) -> Result<RouteVisit> {
        let i = usize::try_from(id / 2).map_err(|_| capacity_error())?;
        let at_end = id % 2 == 0 && i == self.pieces.len();
        require(!at_end || self.domain == RouteDomain::Travel)?;
        let j = if at_end { i.checked_sub(1).ok_or_else(rejected)? } else { i };
        let source = *self.pieces.get(j).ok_or_else(rejected)?;
        let parameter = if id % 2 == 1 {
            interior(source, self.reference)?
        } else {
            endpoint(source, at_end)?
        };
        let position = RoutePosition { piece: u32::try_from(j).map_err(|_| capacity_error())?, parameter };
        let incoming = if id % 2 == 0 && !at_end && (i > 0 || self.domain == RouteDomain::Loop) {
            let k = if i == 0 { self.pieces.len() - 1 } else { i - 1 };
            Some(RoutePosition {
                piece: u32::try_from(k).map_err(|_| capacity_error())?,
                parameter: endpoint(*self.pieces.get(k).ok_or_else(rejected)?, true)?,
            })
        } else {
            None
        };
        let point = point(source, parameter)?;
        Ok(RouteVisit { position, incoming, feet: ClearanceFeet::fixed_point(point, self.reference) })
    }

    pub fn interval(self, index: usize) -> Result<RouteNearestInterval> {
        require(index < self.len())?;
        let wraps = index == 0 && self.wraps();
        let full = wraps && self.words.len() == 2;
        let first = if wraps && !full { self.words.len() - 2 } else { index * 2 };
        let a = self.words[first];
        let b = if full { 0 } else { self.words[index * 2 + 1] };
        let start = self.visit(a)?;
        let end = if a == b { start } else { self.visit(b)? };
        Ok(RouteNearestInterval { start, end, wraps, full, singleton: !full && a == b })
    }
}

impl RouteNearest<'_> {
    fn view(&self) -> View<'_> {
        View { pieces: self.pieces, domain: self.domain, reference: self.reference, words: self.runs.as_slice() }
    }

    pub fn len(&self) -> usize { self.view().len() }
    pub fn is_empty(&self) -> bool { self.runs.is_empty() }

    /// O(1) 按行进次序读取，越界返回 None。周期域跨缝分量排第一。无动态分配。
    pub fn get(&self, index: usize) -> Option<RouteNearestInterval> {
        if index >= self.len() { return None; }
        Some(self.view().interval(index).expect("最近分量的原片位置已核验"))
    }

    pub fn iter(&self) -> impl ExactSizeIterator<Item = RouteNearestInterval> + '_ {
        (0..self.len()).map(|i| self.get(i).expect("已核验分量"))
    }
}
