//! 由各已发布只读入口取得真实几何，对于闭内缩按二维边界、余曲、孤点排列。
use super::{arena::Arena, feature::{self, Carrier, Edge, Feature, Point}, scalar::Scalar};
use super::super::{
    PublishedErosionCurves, PublishedErosionPoints, boolean::{read_compact_point, read_metric_edge, MetricInput},
    geometry::{self, Geometry}, nearest::DistanceSource, view::{AlgebraicBoundaryPieceView, AlgebraicScalarView},
};
use crate::{PublishedAlgebraicRegion, algebraic::{AlgebraicClosedSegment, AlgebraicPoint}, error::{capacity_error, rejected}};
use cosmos_foundation::Result;

/// 两侧均可选任意已发布闭几何。普通精确点保持原普通二次点输入合同。
#[derive(Clone, Copy)]
pub enum AlgebraicDistanceSource<'a> {
    Ordinary(DistanceSource<'a>),
    Region(&'a PublishedAlgebraicRegion),
    Inset(&'a PublishedAlgebraicRegion, &'a PublishedErosionCurves, &'a PublishedErosionPoints),
    Point(AlgebraicPoint),
    PointView([AlgebraicScalarView<'a>; 2]),
    Segment(AlgebraicClosedSegment),
    Empty,
}

impl AlgebraicDistanceSource<'_> {
    pub(super) fn area_count(self) -> usize {
        match self {
            Self::Ordinary(DistanceSource::Region(r)) => r.edge_count(),
            Self::Region(r) | Self::Inset(r, ..) => r.piece_count(),
            _ => 0,
        }
    }

    pub(super) fn count(self) -> Result<usize> {
        match self {
            Self::Ordinary(a) => Ok(a.count()),
            Self::Region(r) => Ok(r.piece_count()),
            Self::Inset(r, c, p) => r.piece_count().checked_add(c.len()).and_then(|n| n.checked_add(p.len())).ok_or_else(capacity_error),
            Self::Empty => Ok(0),
            _ => Ok(1),
        }
    }

    pub(super) fn read(self, index: usize, w: &mut Arena<'_, '_>) -> Result<Feature> {
        use AlgebraicDistanceSource::*;
        let mut g = Geometry::new(w.ledger, w.cancel)?;
        let edge = match self {
            Ordinary(source) if source.is_point() => {
                let p = source.point_in(&mut g)?;
                return Ok(Feature::Point(import_point(w, &g, p)?));
            }
            Ordinary(DistanceSource::Region(r)) => read_metric_edge(&mut g, MetricInput::Legacy(r), index)?,
            Ordinary(source) => {
                geometry::SourceEdge::from_raw(source.edge(index, w.cancel)?, &mut g.numbers, &mut g.eval)?
            }
            Region(r) => read_metric_edge(&mut g, MetricInput::Algebraic(r), index)?,
            Inset(r, ..) if index < r.piece_count() => read_metric_edge(&mut g, MetricInput::Algebraic(r), index)?,
            Inset(r, curves, points) => {
                let i = index - r.piece_count();
                return if i < curves.len() {
                    read_view(w, curves.piece(i).ok_or_else(rejected)?)
                } else {
                    let point = points.point(i - curves.len()).ok_or_else(rejected)?;
                    Ok(Feature::Point(import_view_point(w, point)?))
                };
            }
            Point(point) => {
                let p = read_compact_point(&mut g, point)?;
                return Ok(Feature::Point(import_point(w, &g, p)?));
            }
            PointView(point) => return Ok(Feature::Point(import_view_point(w, point)?)),
            Segment(segment) => {
                let [a, b] = segment.endpoints();
                let [a, b] = [read_compact_point(&mut g, a)?, read_compact_point(&mut g, b)?];
                let [a, b] = [import_point(w, &g, a)?, import_point(w, &g, b)?];
                let [dx, dy] = feature::difference(w, b, a)?;
                let n = dx.neg(w)?;
                let [x, y] = [dy.mul(w, a[0])?, n.mul(w, a[1])?];
                let c = x.add(w, y)?;
                return Ok(Feature::Curve(Edge { carrier: Carrier::Line([dy, n, c]), ends: [a, b] }));
            }
            Empty => return Err(rejected()),
        };
        let mut import = |v| Scalar::import(w, g.numbers.get(v)?);
        let [a, b, c] = edge.carrier.coefficients();
        let [a, b, c] = [import(a)?, import(b)?, import(c)?];
        let carrier = match edge.arc {
            None => Carrier::Line([a, b, c]),
            Some(direction) => Carrier::Circle { center: [a, b], squared_radius: c, direction },
        };
        let [a, b] = edge.endpoints;
        Ok(Feature::Curve(Edge { carrier, ends: [import_point(w, &g, a)?, import_point(w, &g, b)?] }))
    }
}

fn import_point(w: &mut Arena<'_, '_>, g: &Geometry<'_, '_>, [x, y]: geometry::Point) -> Result<Point> {
    Ok([Scalar::import(w, g.numbers.get(x)?)?, Scalar::import(w, g.numbers.get(y)?)?])
}

fn import_view_point(w: &mut Arena<'_, '_>, [x, y]: [AlgebraicScalarView<'_>; 2]) -> Result<Point> {
    Ok([Scalar::import(w, x.0)?, Scalar::import(w, y.0)?])
}

fn read_view(w: &mut Arena<'_, '_>, raw: AlgebraicBoundaryPieceView<'_>) -> Result<Feature> {
    let (carrier, [a, b]) = match raw {
        AlgebraicBoundaryPieceView::Segment(line) => {
            let [a, b] = import_view_point(w, line.normal)?;
            (Carrier::Line([a, b, Scalar::import(w, line.offset.0)?]), line.endpoints)
        }
        AlgebraicBoundaryPieceView::Arc(arc) => {
            let center = import_view_point(w, arc.center)?;
            let squared_radius = Scalar::import(w, arc.radius_squared.0)?;
            (Carrier::Circle { center, squared_radius, direction: arc.direction }, arc.endpoints)
        }
        _ => return Err(rejected()),
    };
    Ok(Feature::Curve(Edge { carrier, ends: [import_view_point(w, a)?, import_view_point(w, b)?] }))
}
