use crate::{
    AlgebraicBoundaryPiece, AlgebraicBoundaryPieceView, ArcDirection, Error, ErrorCode, GridGeometry,
    GridRegionSide, RegionGeometry, Result, WireCarrier, WireNetwork, grid_export::source::Ends,
};

pub use cosmos_region_boundary_checker::GridScalar;

/// 借同一精确发布对象的片段。点编号缺省时，端点仍以独立真值给出。
pub struct ExactEdge<'a> {
    pub coordinates: [[GridScalar<'a>; 2]; 2],
    pub point_ids: Option<[usize; 2]>,
    pub carrier: Option<[GridScalar<'a>; 3]>,
    pub arc: Option<(ArcDirection, GridScalar<'a>)>,
    pub rhs: bool,
    pub carrier_radius: bool,
    pub walk: Option<(usize, usize)>,
    pub side: Option<GridRegionSide>,
}

pub fn exact_counts(source: GridGeometry<'_>) -> Result<[usize; 2]> {
    Ok([source.point_count()?, source.edge_count()])
}

pub fn exact_point(source: GridGeometry<'_>, index: usize) -> Result<[GridScalar<'_>; 2]> {
    if index >= source.point_count()? { return Err(range()); }
    source.point(index)
}

/// 按网格与精确对象共享的边编号读取解析几何，载体沿用发布时的方程。
pub fn exact_edge(source: GridGeometry<'_>, index: usize) -> Result<ExactEdge<'_>> {
    if index >= source.edge_count() { return Err(range()); }
    let raw = source.edge(index)?;
    let (coordinates, point_ids) = match raw.ends {
        Ends::Existing(ids) => ([source.point(ids[0])?, source.point(ids[1])?], Some(ids)),
        Ends::New(points) => (points, None),
    };
    let (carrier, rhs, carrier_radius) = match source {
        GridGeometry::Region(value) => ordinary(value.edge(index).ok_or_else(range)?.geometry),
        GridGeometry::WireSet(value) => {
            let coeffs = match value.edge(index).ok_or_else(range)?.carrier {
                WireCarrier::Line { a, b, c } => [a, b, c],
                WireCarrier::Circle { h, k, radius_squared } => [h, k, radius_squared],
            };
            (Some(coeffs.map(|v| GridScalar::rational(v.into()))), false, false)
        }
        GridGeometry::ContactCurves(value) => ordinary(value.curve(index).ok_or_else(range)?.geometry),
        GridGeometry::AlgebraicRegion(value) => algebraic(value.boundary_piece_view(index).ok_or_else(range)?)?,
        GridGeometry::ErosionCurves(value) => algebraic(value.piece(index).ok_or_else(range)?)?,
        GridGeometry::AlgebraicSegment(_) => (None, false, false),
        _ => return Err(range()),
    };
    Ok(ExactEdge {
        coordinates, point_ids, carrier, rhs, carrier_radius, walk: raw.walk, side: raw.side,
        arc: raw.arc.map(|arc| (arc.direction, arc.radius)),
    })
}

fn ordinary(geometry: RegionGeometry<'_>) -> (Option<[GridScalar<'_>; 3]>, bool, bool) {
    let coeffs = match geometry {
        RegionGeometry::Segment { a, b, c } => [a, b, c],
        RegionGeometry::Arc { h, k, radius_squared, .. } => [h, k, radius_squared],
    };
    (Some(coeffs.map(|v| GridScalar::rational(v.into()))), false, false)
}

fn algebraic(view: AlgebraicBoundaryPieceView<'_>) -> Result<(Option<[GridScalar<'_>; 3]>, bool, bool)> {
    Ok(match view {
        AlgebraicBoundaryPieceView::Segment(v) => {
            let [a, b] = v.normal;
            (Some([a, b, v.offset].map(GridScalar::General)), true, false)
        }
        AlgebraicBoundaryPieceView::Arc(v) => {
            let [h, k] = v.center;
            (Some([h, k, v.radius_squared].map(GridScalar::General)), false, false)
        }
        AlgebraicBoundaryPieceView::Compact(AlgebraicBoundaryPiece::Segment(v)) => {
            let [a, b] = v.normal();
            (Some([a, b, v.offset()].map(GridScalar::Compact)), true, false)
        }
        AlgebraicBoundaryPieceView::Compact(AlgebraicBoundaryPiece::Arc(v)) => {
            let [h, k] = v.center().coordinates();
            (Some([h, k, v.radius()].map(GridScalar::Compact)), false, true)
        }
        _ => return Err(range()),
    })
}

/// 使用网的原支撑点号与规范边正向，面邻接留在独立的半边表。
pub fn network_edge(network: &WireNetwork, index: usize) -> Result<ExactEdge<'_>> {
    let edge = network.edge(index).ok_or_else(range)?;
    let [a, b] = edge.endpoints;
    let coordinates = [network.point(a).ok_or_else(range)?, network.point(b).ok_or_else(range)?]
        .map(|point| point.0.map(|axis| GridScalar::Quadratic(axis.into())));
    let (carrier, arc) = match edge.carrier {
        WireCarrier::Line { a, b, c } => ([a, b, c], None),
        WireCarrier::Circle { h, k, radius_squared } => (
            [h, k, radius_squared],
            Some((ArcDirection::Counterclockwise, GridScalar::positive_root(radius_squared.into()))),
        ),
    };
    Ok(ExactEdge { coordinates, point_ids: Some([a, b]), carrier: Some(carrier.map(|v| GridScalar::rational(v.into()))),
        arc, rhs: false, carrier_radius: false, walk: None, side: None })
}

fn range() -> Error { Error::new(ErrorCode::ResultIndexOutOfRange) }
