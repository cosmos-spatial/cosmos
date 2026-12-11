use crate::error::capacity_error;
use cosmos_foundation::Result;
use cosmos_region_boundary::RegionBoundaryNumbering;

/// 四种记录各按稳定编号紧邻排列，完整目录长度约束后续的记录索引算术。
#[derive(Clone, Copy)]
pub(super) struct Shape {
    pub points: usize,
    pub edges: usize,
    pub walks: usize,
    pub components: usize,
    pub records: usize,
}

impl Shape {
    /// 只含精确点记录的公共目录布局。
    pub fn points_only(points: usize) -> Self {
        Self { points, edges: 0, walks: 0, components: 0, records: points }
    }

    pub fn new(source: &RegionBoundaryNumbering<'_, '_>) -> Result<Self> {
        Self::from_counts(source.point_count(), source.edge_count(), source.walk_count(), source.component_count())
    }

    pub fn from_counts(points: usize, edges: usize, walks: usize, components: usize) -> Result<Self> {
        let records = points.checked_add(edges)
            .and_then(|total| total.checked_add(walks))
            .and_then(|total| total.checked_add(components)).ok_or_else(capacity_error)?;
        u32::try_from(records).map_err(|_| capacity_error())?;
        Ok(Self { points, edges, walks, components, records })
    }
}
