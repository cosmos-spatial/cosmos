use super::*;
use cosmos_intersection::{ArrangementFaces, CanonicalCarrier, SourceDirection};
use cosmos_support_checker::{SupportCarrier, SupportPoint};

pub(in crate::region_boolean) struct ArrangementFrontier<'a>(pub(in crate::region_boolean) &'a ArrangementFaces<'a, 'a, 'a, 'a, 'a>);

impl Frontier for ArrangementFrontier<'_> {
    fn face_count(&self) -> usize { self.0.face_count() }
    fn half_count(&self) -> usize { self.0.components().half_edge_count() }
    fn faces(&self, half: usize) -> Result<[usize; 2]> { self.0.half_edge_faces(half).ok_or_else(rejected) }

    fn endpoints(&self, half: usize) -> Result<[usize; 2]> {
        Ok(self.0.components().half_edge(half).ok_or_else(rejected)?.endpoints)
    }

    fn point(&self, vertex: usize) -> Result<[QuadraticInputLimbs<'_>; 2]> {
        let point = self.0.components().point(vertex).ok_or_else(rejected)?;
        Ok(SupportPoint::from_intersection(&point).0.map(Into::into))
    }

    fn carrier(&self, half: usize) -> Result<([RationalInputLimbs<'_>; 3], Option<ArcDirection>)> {
        let skeleton = self.0.components();
        let events = skeleton.rotation().events();
        let row = skeleton.half_edge(half).ok_or_else(rejected)?;
        let atom = events.edge(row.atom).ok_or_else(rejected)?;
        let carrier = events.source_fragment(atom.carrier_source()).ok_or_else(rejected)?;
        let (coefficients, direction) = match SupportCarrier::from(CanonicalCarrier::from(carrier)) {
            SupportCarrier::Line { a, b, c } => ([a, b, c], None),
            SupportCarrier::Circle { h, k, radius_squared } => {
                let direction = if row.direction == SourceDirection::Forward {
                    ArcDirection::Counterclockwise
                } else { ArcDirection::Clockwise };
                ([h, k, radius_squared], Some(direction))
            }
        };
        Ok((coefficients.map(Into::into), direction))
    }
}
