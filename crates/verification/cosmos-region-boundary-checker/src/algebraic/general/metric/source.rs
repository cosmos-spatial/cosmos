//! 由各已发布只读入口取得真实几何，对分维结果按二维边界、闭曲段、孤点排列。
use super::{arena::Arena, feature::{self, Carrier, Edge, Feature, Point}, scalar::Scalar};
use super::super::{
    PublishedErosionCurves, PublishedErosionPoints, boolean::{read_compact_point, read_metric_edge, MetricInput},
    geometry::{self, Geometry}, nearest::DistanceSource, view::{AlgebraicBoundaryPieceView, AlgebraicScalarView},
};
use crate::{
    PublishedAlgebraicRegion, PublishedContactCurves, PublishedIsolatedContacts, PublishedRegion,
    algebraic::{AlgebraicClosedSegment, AlgebraicPoint}, error::{capacity_error, rejected},
};
use cosmos_pointset_checker::PointSet;
use cosmos_support_checker::{PublishedSupport, PublishedSupportContacts};
use cosmos_foundation::Result;

/// 两侧均可选任意已发布闭几何。普通精确点保持原普通二次点输入合同。
#[derive(Clone, Copy)]
pub enum AlgebraicDistanceSource<'a> {
    Ordinary(DistanceSource<'a>),
    OrdinaryRegionIntersection(&'a PublishedRegion, &'a PublishedContactCurves, &'a PublishedIsolatedContacts),
    OrdinaryWireIntersection(&'a PublishedSupport, &'a PublishedSupportContacts),
    OrdinaryCurves(&'a PublishedContactCurves),
    OrdinaryRegionPoints(&'a PublishedIsolatedContacts),
    OrdinaryWirePoints(&'a PublishedSupportContacts),
    PointSet(&'a PointSet),
    /// 全部真实边界片。传给候选和达值核验，但不参与目标材料的包含判定。
    Boundary(crate::PublishedRegionRef<'a>),
    Region(&'a PublishedAlgebraicRegion),
    Inset(&'a PublishedAlgebraicRegion, &'a PublishedErosionCurves, &'a PublishedErosionPoints),
    OrdinaryIntersection(&'a PublishedAlgebraicRegion, &'a PublishedErosionCurves, &'a PublishedErosionPoints),
    WireIntersection(&'a PublishedErosionCurves, &'a PublishedErosionPoints),
    Curves(&'a PublishedErosionCurves),
    IsolatedPoints(&'a PublishedErosionPoints),
    Point(AlgebraicPoint),
    PointView([AlgebraicScalarView<'a>; 2]),
    Segment(AlgebraicClosedSegment),
    Empty,
}

impl AlgebraicDistanceSource<'_> {
    /// 面积边占据连续前缀。单独选择的边界与余曲即使首尾闭合也不产生材料绕数。
    pub(super) fn area_count(self) -> usize {
        match self {
            Self::Ordinary(DistanceSource::Region(r)) | Self::OrdinaryRegionIntersection(r, ..) => r.edge_count(),
            Self::Region(r) | Self::Inset(r, ..) | Self::OrdinaryIntersection(r, ..) => r.piece_count(),
            _ => 0,
        }
    }

    pub(super) fn count(self) -> Result<usize> {
        match self {
            Self::Ordinary(a) => Ok(a.count()),
            Self::OrdinaryRegionIntersection(r, c, p) => r.edge_count().checked_add(c.curve_count())
                .and_then(|n| n.checked_add(p.point_count())).ok_or_else(capacity_error),
            Self::OrdinaryWireIntersection(w, p) =>
                w.edge_count().checked_add(p.point_count()).ok_or_else(capacity_error),
            Self::OrdinaryCurves(c) => Ok(c.curve_count()),
            Self::OrdinaryRegionPoints(p) => Ok(p.point_count()),
            Self::OrdinaryWirePoints(p) => Ok(p.point_count()),
            Self::PointSet(p) => usize::try_from(p.len()).map_err(|_| capacity_error()),
            Self::Boundary(MetricInput::Legacy(r)) => Ok(r.edge_count()),
            Self::Region(r) | Self::Boundary(MetricInput::Algebraic(r)) => Ok(r.piece_count()),
            Self::Inset(r, c, p) | Self::OrdinaryIntersection(r, c, p) =>
                r.piece_count().checked_add(c.len()).and_then(|n| n.checked_add(p.len())).ok_or_else(capacity_error),
            Self::WireIntersection(c, p) => c.len().checked_add(p.len()).ok_or_else(capacity_error),
            Self::Curves(c) => Ok(c.len()),
            Self::IsolatedPoints(p) => Ok(p.len()),
            Self::Empty => Ok(0),
            _ => Ok(1),
        }
    }

    pub(super) fn read(self, index: usize, w: &mut Arena<'_, '_>) -> Result<Feature> {
        use AlgebraicDistanceSource::*;
        let mut g = Geometry::new(w.ledger, w.cancel)?;
        let edge = match self {
            Ordinary(source) if source.is_point() => return ordinary_point(w, &mut g, source),
            Ordinary(DistanceSource::Region(r)) => read_metric_edge(&mut g, MetricInput::Legacy(r), index)?,
            Ordinary(source) => {
                geometry::SourceEdge::from_raw(source.edge(index, w.cancel)?, &mut g.numbers, &mut g.eval)?
            }
            OrdinaryRegionIntersection(r, ..) if index < r.edge_count() => {
                read_metric_edge(&mut g, MetricInput::Legacy(r), index)?
            }
            OrdinaryRegionIntersection(r, c, p) => {
                let i = index - r.edge_count();
                if i >= c.curve_count() {
                    return region_point(w, &mut g, p, i - c.curve_count());
                }
                geometry::SourceEdge::from_raw(c.edge_input(i, w.cancel)?, &mut g.numbers, &mut g.eval)?
            }
            OrdinaryWireIntersection(s, p) => {
                if index >= s.edge_count() {
                    return wire_point(w, &mut g, p, index - s.edge_count());
                }
                geometry::SourceEdge::from_raw(s.edge_input(index, w.cancel)?, &mut g.numbers, &mut g.eval)?
            }
            OrdinaryCurves(c) =>
                geometry::SourceEdge::from_raw(c.edge_input(index, w.cancel)?, &mut g.numbers, &mut g.eval)?,
            OrdinaryRegionPoints(p) => return region_point(w, &mut g, p, index),
            OrdinaryWirePoints(p) => return wire_point(w, &mut g, p, index),
            PointSet(p) => {
                let i = u64::try_from(index).map_err(|_| capacity_error())?;
                return ordinary_point(w, &mut g, DistanceSource::Point(p.get(i)?));
            }
            Boundary(input) => read_metric_edge(&mut g, input, index)?,
            Region(r) => read_metric_edge(&mut g, MetricInput::Algebraic(r), index)?,
            Inset(r, ..) | OrdinaryIntersection(r, ..) if index < r.piece_count() => {
                read_metric_edge(&mut g, MetricInput::Algebraic(r), index)?
            }
            Inset(r, c, p) | OrdinaryIntersection(r, c, p) => {
                return read_contacts(w, c, p, index - r.piece_count());
            }
            WireIntersection(c, p) => return read_contacts(w, c, p, index),
            Curves(c) => return read_view(w, c.piece(index).ok_or_else(rejected)?),
            IsolatedPoints(p) => return read_isolated(w, p, index),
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

/// 每个点的两轴共用一个二次域。不同表项之间无须共用底根。
fn ordinary_point(w: &mut Arena<'_, '_>, g: &mut Geometry<'_, '_>, point: DistanceSource<'_>) -> Result<Feature> {
    let p = point.point_in(g)?;
    Ok(Feature::Point(import_point(w, g, p)?))
}

fn region_point(
    w: &mut Arena<'_, '_>, g: &mut Geometry<'_, '_>, p: &PublishedIsolatedContacts, i: usize,
) -> Result<Feature> {
    ordinary_point(w, g, DistanceSource::RegionPoint(p.point(i).ok_or_else(rejected)?))
}

fn wire_point(
    w: &mut Arena<'_, '_>, g: &mut Geometry<'_, '_>, p: &PublishedSupportContacts, i: usize,
) -> Result<Feature> {
    ordinary_point(w, g, DistanceSource::WirePoint(p.point(i).ok_or_else(rejected)?))
}

/// 按冻结顺序复读同一条曲段或孤点。点编号从曲段前缀之后起算。
fn read_contacts(
    w: &mut Arena<'_, '_>, curves: &PublishedErosionCurves, points: &PublishedErosionPoints, i: usize,
) -> Result<Feature> {
    if i < curves.len() {
        read_view(w, curves.piece(i).ok_or_else(rejected)?)
    } else {
        read_isolated(w, points, i - curves.len())
    }
}

fn read_isolated(w: &mut Arena<'_, '_>, points: &PublishedErosionPoints, i: usize) -> Result<Feature> {
    let point = points.point(i).ok_or_else(rejected)?;
    Ok(Feature::Point(import_view_point(w, point)?))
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
