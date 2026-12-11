use crate::error::{capacity_error, observe, rejected, require};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{ArrangementComponents, ArrangementMaterial, CanonicalCarrier, RefinedHalfEdgeView};
use cosmos_region_boundary::{ArrangementRegionBoundary, CanonicalRegionBoundary, RegionBoundaryEdge, RegionBoundaryNumbering};
use cosmos_support_checker::CheckedArrangementRegion;

pub(super) const UNSET: u64 = u64::MAX;

pub(super) fn slot(index: usize) -> Result<u64> {
    u64::try_from(index).map_err(|_| capacity_error())
}

pub(super) fn index(slot: u64) -> Result<usize> {
    usize::try_from(slot).map_err(|_| rejected())
}

pub(super) type CheckedRegion<'s> = CheckedArrangementRegion<'s, 's, 's, 's, 's, 's, 's>;
pub(super) type Material<'s> = ArrangementMaterial<'s, 's, 's, 's, 's, 's>;
pub(super) type Skeleton<'s> = ArrangementComponents<'s, 's, 's, 's>;
type Boundary<'s> = ArrangementRegionBoundary<'s, 's, 's, 's, 's, 's, 's, 's, 's>;
type Partition<'s> = CanonicalRegionBoundary<'s, 's, 's, 's, 's, 's, 's, 's, 's, 's, 's>;

/// 借出实际候选的来源链，并把所有可遍历目录约束在独立材料域内。
pub(super) struct Source<'c, 's, 'o> {
    pub(super) candidate: &'c RegionBoundaryNumbering<'s, 'o>,
    pub(super) partition: &'s Partition<'s>,
    pub(super) boundary: &'s Boundary<'s>,
    pub(super) material: &'s Material<'s>,
}

impl<'c, 's, 'o> Source<'c, 's, 'o> {
    pub(super) fn bind(checked: &CheckedRegion<'s>, candidate: &'c RegionBoundaryNumbering<'s, 'o>) -> Result<Self> {
        let keys = candidate.source_component_keys();
        let partition = keys.source_walk_starts().source_partition();
        let boundary = partition.source_boundary();
        let material = checked.material();
        require(core::ptr::eq(material, boundary.checked().material()))?;
        let faces = material.faces();
        let skeleton = faces.components();
        let subedges = skeleton.half_edge_count() / 2;
        let piece_count = partition.piece_count();
        let components = keys.component_count();
        require(piece_count == boundary.boundary_edge_count() && piece_count <= subedges)?;
        require(partition.point_count() <= piece_count && partition.point_count() <= skeleton.vertex_count())?;
        require(partition.edge_count() <= piece_count && partition.walk_count() <= partition.edge_count())?;
        require(partition.walk_count() == boundary.walk_count())?;
        require(components > 0 && components <= faces.face_count() && components == boundary.holes().end)?;
        require(candidate.point_count() == partition.point_count()
            && candidate.edge_count() == partition.edge_count()
            && candidate.walk_count() == partition.walk_count()
            && candidate.component_count() == components)?;
        Ok(Self { candidate, partition, boundary, material })
    }

    /// 同一目录大小下，一侧全部映射和逆映射恒等即证明置换；重复源号会与其逆映射冲突。
    pub(super) fn verify_maps(&self, cancel: CancellationToken<'_>) -> Result<()> {
        let candidate = self.candidate;
        for stable in 0..candidate.point_count() {
            observe(cancel)?;
            let source = candidate.source_point(stable).ok_or_else(rejected)?;
            require(source < candidate.point_count() && candidate.stable_point(source) == Some(stable))?;
        }
        for stable in 0..candidate.edge_count() {
            observe(cancel)?;
            let source = candidate.source_edge(stable).ok_or_else(rejected)?;
            require(source < candidate.edge_count() && candidate.stable_edge(source) == Some(stable))?;
        }
        for stable in 0..candidate.walk_count() {
            observe(cancel)?;
            let source = candidate.source_walk(stable).ok_or_else(rejected)?;
            require(source < candidate.walk_count() && candidate.stable_walk(source) == Some(stable))?;
        }
        for stable in 0..candidate.component_count() {
            observe(cancel)?;
            let source = candidate.source_component(stable).ok_or_else(rejected)?;
            require(source < candidate.component_count() && candidate.stable_component(source) == Some(stable))?;
        }
        Ok(())
    }

    pub(super) fn piece(&self, piece: usize) -> Result<(usize, RegionBoundaryEdge)> {
        let index = self.partition.source_edge(piece).ok_or_else(rejected)?;
        Ok((index, self.boundary.boundary_edge(index).ok_or_else(rejected)?))
    }
}

/// 已检事件中的代表源只用于借出真实载体。代表源的参数区间与子边范围无关。
pub(super) fn carrier<'s>(skeleton: &Skeleton<'s>, half: &RefinedHalfEdgeView) -> Result<CanonicalCarrier<'s, 's, 's>> {
    let events = skeleton.rotation().events();
    let edge = events.edge(half.atom).ok_or_else(rejected)?;
    Ok(events.source_fragment(edge.carrier_source()).ok_or_else(rejected)?.into())
}
