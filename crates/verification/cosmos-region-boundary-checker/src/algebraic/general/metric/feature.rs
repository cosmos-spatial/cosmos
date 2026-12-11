//! 通用量测使用真实线弧载体和有序端点；点作为零维特征直接保存。
use super::{arena::Arena, scalar::Scalar};
use crate::error::rejected;
use cosmos_foundation::Result;
use cosmos_intersection::ArcDirection;
use core::cmp::Ordering::{self, Equal, Greater, Less};

pub(super) type Point = [Scalar; 2];

#[derive(Clone, Copy)]
pub(super) enum Feature { Point(Point), Curve(Edge) }

#[derive(Clone, Copy)]
pub(super) enum Carrier {
    Line([Scalar; 3]),
    Circle { center: Point, squared_radius: Scalar, direction: ArcDirection },
}

#[derive(Clone, Copy)]
pub(super) struct Edge {
    pub(super) carrier: Carrier,
    pub(super) ends: [Point; 2],
}

impl Feature {
    pub(super) fn representative(self) -> Point {
        match self { Self::Point(p) => p, Self::Curve(edge) => edge.ends[0] }
    }

    pub(super) fn bounds(self, w: &mut Arena<'_, '_>) -> Result<[Option<[i64; 2]>; 2]> {
        let limits = match self {
            Self::Point(p) => p.map(|p| p.range(w)),
            Self::Curve(Edge { carrier: Carrier::Line(_), ends: [a, b] }) => {
                core::array::from_fn(|i| a[i].range(w).zip(b[i].range(w)).map(|(a, b)| a.join(b)))
            }
            Self::Curve(Edge { carrier: Carrier::Circle { center, squared_radius, .. }, .. }) => {
                let radius = squared_radius.range(w).and_then(super::range::Range::sqrt);
                center.map(|c| c.range(w).zip(radius).and_then(|(c, r)| Some(c.sub(r)?.join(c.add(r)?))))
            }
        };
        Ok(limits.map(|r| r.and_then(super::range::Range::fixed)))
    }
}

impl Edge {
    /// @pre 该点已证明位于无限解析载体。闭端点和跨角序零点均属于原闭弧。
    pub(super) fn contains(self, w: &mut Arena<'_, '_>, point: Point) -> Result<bool> {
        let [mut a, mut b] = self.ends;
        match self.carrier {
            Carrier::Line(_) => {
                if compare(w, a, b)? == Greater { core::mem::swap(&mut a, &mut b); }
                Ok(compare(w, a, point)? != Greater && compare(w, point, b)? != Greater)
            }
            Carrier::Circle { center, direction, .. } => {
                if matches!(direction, ArcDirection::Clockwise) { core::mem::swap(&mut a, &mut b); }
                let ab = angle(w, center, a, b)?;
                let ap = angle(w, center, a, point)? != Greater;
                let pb = angle(w, center, point, b)? != Greater;
                match ab { Greater => Ok(ap || pb), Less => Ok(ap && pb), Equal => Err(rejected()) }
            }
        }
    }
}

pub(super) fn compare(w: &mut Arena<'_, '_>, a: Point, b: Point) -> Result<Ordering> {
    let x = a[0].compare(w, b[0])?;
    if x == Equal { a[1].compare(w, b[1]) } else { Ok(x) }
}

fn angle(w: &mut Arena<'_, '_>, center: Point, a: Point, b: Point) -> Result<Ordering> {
    let a = difference(w, a, center)?;
    let b = difference(w, b, center)?;
    let axis = |w: &mut Arena<'_, '_>, [x, y]: Point| -> Result<bool> {
        let vertical = y.sign(w)?;
        Ok(vertical == Less || vertical == Equal && x.sign(w)? == Less)
    };
    let [ha, hb] = [axis(w, a)?, axis(w, b)?];
    if ha != hb { return Ok(ha.cmp(&hb)); }
    let [p, q] = [a[0].mul(w, b[1])?, a[1].mul(w, b[0])?];
    Ok(p.compare(w, q)?.reverse())
}

pub(super) fn difference(w: &mut Arena<'_, '_>, a: Point, b: Point) -> Result<Point> {
    Ok([a[0].sub(w, b[0])?, a[1].sub(w, b[1])?])
}

pub(super) fn sum(w: &mut Arena<'_, '_>, a: Point, b: Point) -> Result<Point> {
    Ok([a[0].add(w, b[0])?, a[1].add(w, b[1])?])
}

pub(super) fn scale(w: &mut Arena<'_, '_>, a: Point, t: Scalar) -> Result<Point> {
    Ok([a[0].mul(w, t)?, a[1].mul(w, t)?])
}

pub(super) fn norm(w: &mut Arena<'_, '_>, a: Point) -> Result<Scalar> {
    let [x, y] = [a[0].square(w)?, a[1].square(w)?];
    x.add(w, y)
}

pub(super) fn distance(w: &mut Arena<'_, '_>, a: Point, b: Point) -> Result<Scalar> {
    let ab = difference(w, a, b)?;
    norm(w, ab)
}
