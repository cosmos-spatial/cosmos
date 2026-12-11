use super::{GridGeometry, GridRegionSide, inconsistent, input::ExactPoint};
use crate::{AlgebraicBoundaryPiece, AlgebraicBoundaryPieceView, ArcDirection, RegionGeometry,
    Result, WireCarrier};
use cosmos_region_boundary_checker::GridScalar;

pub(crate) struct RawEdge<'a> {
    pub(crate) ends: Ends<'a>,
    pub(crate) arc: Option<Arc<'a>>,
    pub(crate) walk: Option<(usize, usize)>,
    pub(crate) side: Option<GridRegionSide>,
}

pub(crate) enum Ends<'a> {
    Existing([usize; 2]),
    New([ExactPoint<'a>; 2]),
}

pub(crate) struct Arc<'a> {
    pub(crate) center: ExactPoint<'a>,
    pub(crate) radius: GridScalar<'a>,
    pub(crate) direction: ArcDirection,
}

impl<'a> GridGeometry<'a> {
    pub(crate) fn edge(self, i: usize) -> Result<RawEdge<'a>> {
        let opaque = |ends, arc| RawEdge { ends: Ends::New(ends), arc, walk: None, side: None };
        Ok(match self {
            Self::WireSet(wire) => {
                let edge = wire.edge(i).ok_or_else(inconsistent)?;
                let arc = match edge.carrier {
                    WireCarrier::Line { .. } => None,
                    WireCarrier::Circle { h, k, radius_squared } => Some(Arc {
                        center: [h, k].map(|v| GridScalar::rational(v.into())),
                        radius: GridScalar::positive_root(radius_squared.into()),
                        direction: ArcDirection::Counterclockwise,
                    }),
                };
                RawEdge { ends: Ends::Existing(edge.endpoints), arc, walk: None, side: None }
            }
            Self::Region(region) => {
                let edge = region.edge(i).ok_or_else(inconsistent)?;
                RawEdge {
                    ends: Ends::Existing(edge.endpoints), arc: ordinary_arc(edge.geometry),
                    walk: Some((edge.walk, edge.successor)),
                    side: Some(GridRegionSide { left: edge.left_component, right: edge.right_component }),
                }
            }
            Self::AlgebraicRegion(region) => {
                let (ends, arc) = algebraic_piece(region.boundary_piece_view(i).ok_or_else(inconsistent)?)?;
                let walk = region.boundary_piece_topology(i).ok_or_else(inconsistent)?;
                RawEdge { walk: Some(walk), ..opaque(ends, arc) }
            }
            Self::ContactCurves(curves) => {
                let edge = curves.curve(i).ok_or_else(inconsistent)?;
                let ends = edge.endpoints.map(|v| v.0.map(|x| GridScalar::Quadratic(x.into())));
                opaque(ends, ordinary_arc(edge.geometry))
            }
            Self::ErosionCurves(curves) => {
                let (ends, arc) = algebraic_piece(curves.piece(i).ok_or_else(inconsistent)?)?;
                opaque(ends, arc)
            }
            Self::AlgebraicSegment(segment) => {
                opaque(segment.endpoints().map(|p| p.coordinates().map(GridScalar::Compact)), None)
            }
            _ => return Err(inconsistent()),
        })
    }

    pub(super) fn has_separate_edge_points(self) -> bool {
        matches!(self, Self::AlgebraicRegion(_) | Self::ContactCurves(_) | Self::ErosionCurves(_)
            | Self::AlgebraicSegment(_))
    }
}

fn ordinary_arc(geometry: RegionGeometry<'_>) -> Option<Arc<'_>> {
    match geometry {
        RegionGeometry::Segment { .. } => None,
        RegionGeometry::Arc { h, k, radius_squared, direction } => Some(Arc {
            center: [h, k].map(|v| GridScalar::rational(v.into())),
            radius: GridScalar::positive_root(radius_squared.into()),
            direction,
        }),
    }
}

fn algebraic_piece(view: AlgebraicBoundaryPieceView<'_>) -> Result<([ExactPoint<'_>; 2], Option<Arc<'_>>)> {
    Ok(match view {
        AlgebraicBoundaryPieceView::Compact(AlgebraicBoundaryPiece::Segment(segment)) => {
            (segment.endpoints().map(|p| p.coordinates().map(GridScalar::Compact)), None)
        }
        AlgebraicBoundaryPieceView::Compact(AlgebraicBoundaryPiece::Arc(arc)) => {
            let compact = |p: crate::AlgebraicPoint| p.coordinates().map(GridScalar::Compact);
            (arc.endpoints().map(compact), Some(Arc {
                center: compact(arc.center()), radius: GridScalar::Compact(arc.radius()),
                direction: arc.direction(),
            }))
        }
        AlgebraicBoundaryPieceView::Segment(segment) => {
            (segment.endpoints.map(|p| p.map(GridScalar::General)), None)
        }
        AlgebraicBoundaryPieceView::Arc(arc) => {
            (arc.endpoints.map(|p| p.map(GridScalar::General)), Some(Arc {
                center: arc.center.map(GridScalar::General), radius: GridScalar::General(arc.radius),
                direction: arc.direction,
            }))
        }
        _ => return Err(inconsistent()),
    })
}
