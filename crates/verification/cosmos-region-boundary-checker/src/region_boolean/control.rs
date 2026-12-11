use super::{Execution, InputDomain, PreparedRegion, PublishedRegion};
use crate::{CheckedRegionBoundaryNumbering, PublishedRegionEdge, PublishedRegionWalk, RegionBoundaryCheckCapacity, RegionBoundaryCheckStorage, RegionCoordinate, RegionPoint, RegionRational, error::capacity_error};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{
    ArrangementComponents, ArrangementComponentsCapacity, ArrangementComponentsStorage,
    ArrangementFaceCapacity, ArrangementFaceStorage, ArrangementFaces, ArrangementMaterial,
    ArrangementMaterialCapacity, ArrangementMaterialStorage, ArrangementRotation, ArrangementRotationPlan,
    ArrangementRotationStorage, BoundEventMergePlan, CompleteEventMerge, ContourInput, EventMergeStorage,
    FragmentCandidateCapacity, FragmentCandidateWorkspace, FragmentCandidates,
    MaterialBooleanOperation, MaterialMember, PreparedFragmentCandidates, PrimitiveFragment, RefinedHalfEdgeView,
};
use cosmos_region_boundary::{
    ArrangementRegionBoundary, CanonicalRegionBoundary, RegionBoundaryCapacity, RegionBoundaryComponentKeys,
    RegionBoundaryComponentKeysCapacity, RegionBoundaryComponentKeysStorage, RegionBoundaryNumbering,
    RegionBoundaryNumberingCapacity, RegionBoundaryNumberingStorage, RegionBoundaryPartitionCapacity,
    RegionBoundaryPartitionStorage, RegionBoundaryStorage, RegionBoundaryWalkStarts,
    RegionBoundaryWalkStartsCapacity, RegionBoundaryWalkStartsStorage, RegionIntersectionDimension,
};
use cosmos_runtime::{BudgetedScratch, LedgerSnapshot, ResourceLedger, resource_entry_control_cost, shared_result_control_cost};
use cosmos_support_checker::{
    CheckedArrangementRegion, CheckedEventEmbedding, EventEmbeddingCapacity, EventEmbeddingStorage,
    RegionCheckCapacity, RegionCheckStorage, RegionOwnership, contour_event_geometry_control_bytes,
    contour_event_numeric_leaf_bytes, region_width_control_bytes,
};
use core::{iter::StepBy, mem::size_of, ops::Range, slice::Iter};

mod arcs;
mod supporting;

/// 稳定点和边共用已发布精确投影，另计区域游走和绑定的定长控制。
pub(super) fn contour_adapter_control_bytes() -> usize {
    use super::input::BoundContours;
    use cosmos_support_checker::{ProjectionEdge, projection_control_bytes};
    projection_control_bytes() + size_of::<(
        [&[&PublishedRegion]; 3], [Result<ProjectionEdge<'_>>; 2],
        [BoundContours<'_, '_, '_, '_, 2>; 3], [BoundContours<'_, '_, '_, '_, 1>; 2],
        [PrimitiveFragment<'_, '_, '_>; 2], [ContourInput<'_, '_, '_>; 2],
        [Option<PublishedRegionWalk<'_>>; 2], [Option<PublishedRegionEdge<'_>>; 2],
        [Option<RegionPoint<'_>>; 3], [&[ContourInput<'_, '_, '_>]; 3],
        BudgetedScratch<'_, ContourInput<'_, '_, '_>>, Result<BudgetedScratch<'_, ContourInput<'_, '_, '_>>>,
        [RegionRational<'_>; 4], [RegionCoordinate<'_>; 3], [CancellationToken<'_>; 4],
        [&[u32]; 4], [Result<bool>; 2],
        [usize; 16], [u64; 10], [Result<()>; 3],
    )>()
}

/// 固定控制按实际类型取尺寸。候选、精确幅值和见证的批量存储另外计费。
pub(super) fn control_bytes(domain: InputDomain) -> Result<u64> {
    // 轮廓适配的 owner 由其控制额度另计。此处的 40 个槽覆盖双输入归属、事件、
    // 环序、骨架、真面、双材料与结果面、边界编号和独立检查，含取得过程的转交槽。
    let owners = 40 * size_of::<BudgetedScratch<'_, u64>>();
    let input = contour_adapter_control_bytes() + size_of::<(
        [[&PublishedRegion; 2]; 7], [&[ContourInput<'_, '_, '_>]; 4], [&[usize]; 4],
    )>();
    let geometry = step::<FragmentCandidateCapacity, FragmentCandidates<'_, '_, '_, '_, '_>, FragmentCandidateWorkspace<'_>>()
        + size_of::<([PreparedFragmentCandidates<'_, '_, '_, '_, '_>; 2], Result<PreparedFragmentCandidates<'_, '_, '_, '_, '_>>)>()
        + step::<BoundEventMergePlan<'_, '_, '_, '_, '_>, CompleteEventMerge<'_, '_, '_, '_, '_>, EventMergeStorage<'_, '_, '_, '_, '_, '_>>()
        + BoundEventMergePlan::planning_control_bytes()
        + step::<EventEmbeddingCapacity, CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>, EventEmbeddingStorage<'_>>()
        + EventEmbeddingCapacity::fixed_control_bytes()
        + step::<ArrangementRotationPlan<'_, '_, '_, '_>, ArrangementRotation<'_, '_, '_, '_>, ArrangementRotationStorage<'_, '_>>()
        + step::<ArrangementComponentsCapacity, ArrangementComponents<'_, '_, '_, '_>, ArrangementComponentsStorage<'_, '_, '_>>()
        + step::<ArrangementFaceCapacity, ArrangementFaces<'_, '_, '_, '_, '_>, ArrangementFaceStorage<'_, '_>>()
        + size_of::<Result<Option<ArrangementFaces<'_, '_, '_, '_, '_>>>>()
        + size_of::<([u64; 2], InputDomain, Result<Option<u64>>)>()
        + size_of::<(FragmentCandidateWorkspace<'_>, [&[u64]; 3], [Result<usize>; 2])>();
    // 环序定容返回后才构造、检查材料；材料 Checker 返回后才查编号。
    // 三次位宽扫描的临时数据取峰值，计划、环序、凭据及返回槽仍单独计入。
    let width_control = region_width_control_bytes()
        .max(ArrangementComponents::subdivision_input_bits_control_bytes())
        .max(ArrangementRotation::input_bits_control_bytes());
    let material = 2 * step::<ArrangementMaterialCapacity, Material<'_>, ArrangementMaterialStorage<'_, '_>>()
        + 2 * size_of::<RegionOwnership<'_>>()
        + 2 * step::<RegionCheckCapacity, CheckedMaterial<'_>, RegionCheckStorage<'_>>()
        + width_control
        + size_of::<(
            [&Material<'_>; 2], &[usize], &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
            RegionCheckStorage<'_>, Result<[CheckedMaterial<'_>; 2]>, CancellationToken<'_>,
        )>()
        + combined_material_bytes();
    let boundary = step::<RegionBoundaryCapacity, ArrangementRegionBoundary<'_, '_, '_, '_, '_, '_, '_, '_, '_>, RegionBoundaryStorage<'_, '_>>()
        + step::<RegionBoundaryPartitionCapacity, CanonicalRegionBoundary<'_, '_, '_, '_, '_, '_, '_, '_, '_, '_, '_>, RegionBoundaryPartitionStorage<'_, '_>>()
        + step::<RegionBoundaryWalkStartsCapacity, RegionBoundaryWalkStarts<'_, '_, '_, '_, '_, '_, '_, '_, '_, '_, '_, '_, '_>, RegionBoundaryWalkStartsStorage<'_, '_>>()
        + step::<RegionBoundaryComponentKeysCapacity, RegionBoundaryComponentKeys<'_, '_>, RegionBoundaryComponentKeysStorage<'_, '_>>()
        + step::<RegionBoundaryNumberingCapacity, RegionBoundaryNumbering<'_, '_>, RegionBoundaryNumberingStorage<'_, '_>>()
        + step::<RegionBoundaryCheckCapacity, CheckedRegionBoundaryNumbering<'_, '_, '_>, RegionBoundaryCheckStorage<'_>>();
    // 原始事件回调保留发布来源和归属。面回调按值移交，仅携带材料消费所需借用。
    let callbacks = size_of::<(
        (&Execution<'_, '_>, &[&PublishedRegion; 2], &[ContourInput<'_, '_, '_>], &[usize], &fn()),
        [(&Execution<'_, '_>, &[usize], &fn()); 3],
        &ArrangementFaces<'_, '_, '_, '_, '_>, &CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>,
    )>();
    let entry = size_of::<Execution<'_, '_>>() + size_of::<ResourceLedger>()
        + size_of::<Result<ResourceLedger>>()
        + size_of::<(super::path::Request<'_>, [super::path::Strategy; 4], Result<Option<PreparedRegion<'_>>>)>()
        + size_of::<(&Execution<'_, '_>, MaterialBooleanOperation)>()
        + 5 * size_of::<&fn()>() + 2 * size_of::<MaterialBooleanOperation>() + 2 * size_of::<InputDomain>()
        + 2 * size_of::<LedgerSnapshot>() + 5 * size_of::<Result<PreparedRegion<'_>>>()
        + 3 * size_of::<Result<PublishedRegion>>();
    let runtime = resource_entry_control_cost::<u32>()?;
    let publication = shared_result_control_cost::<u32>()?;
    let numeric_leaf = contour_event_numeric_leaf_bytes().ok_or_else(capacity_error)?;

    let arc = if domain == InputDomain::LineArc { arcs::local_bytes() } else { 0 };
    let common = contour_event_geometry_control_bytes(domain == InputDomain::LineArc);
    [owners, input, geometry, material, boundary, entry, callbacks, supporting::local_bytes(), arc, common]
        .into_iter()
        .try_fold(runtime.checked_add(publication).and_then(|sum| sum.checked_add(numeric_leaf))
            .ok_or_else(capacity_error)?, |sum, bytes| {
            let bytes = u64::try_from(bytes).map_err(|_| capacity_error())?;
            sum.checked_add(bytes).ok_or_else(capacity_error)
        })
}

/// 维度入口沿用线弧控制上界，另外计入只读判读和按值终裁的控制。
pub(super) fn dimension_control_bytes() -> Result<u64> {
    let entry_and_returns = size_of::<(
        &CancellationToken<'_>, [CancellationToken<'_>; 4],
        [Result<RegionIntersectionDimension>; 10], Result<()>,
    )>();
    // 同批归属比较和面、边、点遍历共用固定游标。顶点星迭代器同时持有
    // 原环游标、细分借用，以及额外圆极点的两个出边编号。
    let scan = size_of::<(
        [&CheckedMaterial<'_>; 4], [&Material<'_>; 5],
        &ArrangementFaces<'_, '_, '_, '_, '_>, &ArrangementComponents<'_, '_, '_, '_>,
        [&[usize]; 4], [Iter<'_, usize>; 4], [&usize; 2],
        [Range<usize>; 3], StepBy<Range<usize>>, [Option<[usize; 2]>; 4],
        [Option<RefinedHalfEdgeView>; 2], [usize; 16],
        [Option<MaterialMember>; 2], [Result<bool>; 4], [bool; 4],
    )>();
    let query = u64::try_from(entry_and_returns + scan).map_err(|_| capacity_error())?;
    control_bytes(InputDomain::LineArc)?.checked_add(query).ok_or_else(capacity_error)
}

type Material<'a> = ArrangementMaterial<'a, 'a, 'a, 'a, 'a, 'a>;
type CheckedMaterial<'a> = CheckedArrangementRegion<'a, 'a, 'a, 'a, 'a, 'a, 'a>;

/// 组合候选、凭据及其返回槽独立于两份输入材料。成员批量槽由账目另行预留。
fn combined_material_bytes() -> usize {
    size_of::<Material<'_>>() + size_of::<Result<Material<'_>>>()
        + size_of::<CheckedMaterial<'_>>() + size_of::<Result<CheckedMaterial<'_>>>()
        + 2 * size_of::<&mut [Option<MaterialMember>]>()
        + size_of::<Option<(MaterialBooleanOperation, [&Material<'_>; 2])>>()
        + 2 * size_of::<[&Material<'_>; 2]>() + 3 * size_of::<[&CheckedMaterial<'_>; 2]>()
        + size_of::<([MaterialBooleanOperation; 2], [bool; 3], [MaterialMember; 4], [MaterialMember; 2], usize)>()
}

// 一步保守计入外层及实际入口的容量描述、布局返回槽、借用表、借用表转交及结果。
fn step<Capacity, View, Storage>() -> usize {
    2 * size_of::<Capacity>() + size_of::<Result<Capacity>>()
        + size_of::<View>() + size_of::<Result<View>>() + 2 * size_of::<Storage>()
}
