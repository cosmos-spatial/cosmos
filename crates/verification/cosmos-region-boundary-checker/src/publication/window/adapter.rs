//! 将真实发布目录只读适配为 Producer 所需的稳定索引和窄域数据。

use super::{PublishedRegion, source::{line, narrow, point, radius_squared}};
use crate::{PublishedRegionGeometry::{Arc, Segment}, PublishedRegionWalk, error::rejected};
use cosmos_foundation::Result;
use cosmos_intersection::ArcDirection::Counterclockwise;
use cosmos_region_boundary::window_clip::{ClipPoint, WindowCarrier, WindowInputCounts, WindowInputEdge, WindowRegionView};

pub(super) struct View<'a> {
    region: &'a PublishedRegion,
    first_walk: Option<PublishedRegionWalk<'a>>,
}

impl<'a> View<'a> {
    pub fn new(region: &'a PublishedRegion) -> Result<Self> {
        let first_walk = if region.walk_count() == 1 { Some(region.walk(0).ok_or_else(rejected)?) } else { None };
        Ok(Self { region, first_walk })
    }
}

impl WindowRegionView for View<'_> {
    fn counts(&self) -> WindowInputCounts {
        WindowInputCounts { points: self.region.point_count(), edges: self.region.edge_count(), walks: self.region.walk_count(),
            components: self.region.component_count(), first_walk_edges: self.first_walk.as_ref().map_or(0, PublishedRegionWalk::edge_count) }
    }

    fn walk_edge(&self, position: usize) -> Result<usize> {
        self.first_walk.as_ref().and_then(|walk| walk.edge(position)).ok_or_else(rejected)
    }

    fn point(&self, index: usize) -> Result<Option<ClipPoint>> { point(self.region, index) }

    fn edge(&self, index: usize) -> Result<WindowInputEdge> {
        let edge = self.region.edge(index).ok_or_else(rejected)?;
        let carrier = match edge.geometry {
            Segment { .. } => WindowCarrier::Segment { coefficients_fit: line(edge.geometry).is_some() },
            Arc { h, k, radius_squared: radius, direction } => {
                let circle = narrow(h).zip(narrow(k)).zip(radius_squared(radius)).map(|((h, k), r2)| [h, k, r2]);
                WindowCarrier::Arc { circle, counterclockwise: matches!(direction, Counterclockwise) }
            }
        };
        Ok(WindowInputEdge { endpoints: edge.endpoints, carrier })
    }
}
