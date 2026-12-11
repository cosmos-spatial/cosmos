use super::{ContourSelfRelationConclusion, input::BatchSize};
use crate::{
    CheckedEventEmbedding, ContourPassage, ContourRelationCapacity, ContourRelationConclusion,
    ContourRelationReport, ContourRelationStorage, EventEmbeddingCapacity, EventEmbeddingStorage,
    OriginalFragmentPosition, SupportPoint, check::ExactNumbers,
    complete_events::{contour_event_geometry_control_bytes, contour_event_numeric_leaf_bytes, contour_event_storage_control_bytes},
    contour_relation::{classify::PointClassifier, incidence::Incidences, passage_key::PassageKey, visits::Visit},
    error::overflow,
};
use cosmos_foundation::{CancellationState, CancellationToken, Result};
use cosmos_intersection::{ContourInput, FragmentIntersectionPoint, PointInput, PrimitiveFragment, SupportPredicates};
use cosmos_memory::TypedScratch;
use cosmos_numeric::{QuadraticComparisonCapacity, QuadraticRef, RationalRef};
use cosmos_runtime::{BudgetedScratch, LedgerSnapshot, PendingCharge, ResourceLedger, resource_entry_control_cost};
use core::{alloc::Layout, cmp::Ordering, mem::size_of};

/// 地址表批量容量另外付费。两遍扫描串行，扫描借用、闭包、排序游标和返回值按定长计入。
pub(super) fn preparation_bytes() -> Result<u64> {
    let table = size_of::<(
        BudgetedScratch<'_, [usize; 2]>, [&[[usize; 2]]; 4], [[usize; 2]; 6],
        [usize; 10], [u64; 5], [Result<Ordering>; 3], [Result<usize>; 2], [Result<()>; 2],
    )>();
    bytes(entry() + scan_bytes() + table, 0)
}

// 首遍保留固定费、剩余额度、当前地址表完整请求和覆盖值及其检查返回。
fn scan_bytes() -> usize {
    size_of::<(
        [&[ContourInput<'_, '_, '_>]; 3], [PrimitiveFragment<'_, '_, '_>; 2],
        [PointInput<'_, '_, '_>; 4], [&QuadraticRef<'_, '_, '_>; 3], [&RationalRef<'_, '_>; 5],
        [&[u32]; 6], [Result<u64>; 7], [usize; 8], [u64; 11], Result<(usize, [u64; 2])>,
        &mut usize, &mut u64, &u64,
    )>()
}

/// 逐轮廓入口在批量计量期间保留的输入、取消、费用及其返回槽。
pub(super) fn self_relation_preparation_bytes() -> Result<u64> {
    u64::try_from(size_of::<(
        &[ContourInput<'_, '_, '_>], CancellationToken<'_>, [u64; 3], [Result<u64>; 2],
        Result<ContourSelfRelationConclusion>,
    )>()).map_err(|_| overflow())
}

/// 逐轮廓入口可能在后续资格核验中持有首个自持报告。全几何和仅资格路径串行，
/// 底层精确算术沿用全几何费用；局部扫描、资格包装、位置回填和提交控制另外计入。
pub(super) fn self_relation_geometry_bytes() -> Result<u64> {
    let outer = size_of::<(
        [&[ContourInput<'_, '_, '_>]; 3], [&ContourInput<'_, '_, '_>; 2],
        [&ResourceLedger; 3], [CancellationToken<'_>; 4], [usize; 6], [u64; 5],
        [Result<ContourSelfRelationConclusion>; 3], [Option<ContourRelationReport>; 3],
        [ContourRelationReport; 3], [ContourPassage; 4], [OriginalFragmentPosition; 4],
    )>();
    let qualification = size_of::<(
        BudgetedScratch<'_, u32>, [&mut [u32]; 4],
        QuadraticComparisonCapacity, Result<QuadraticComparisonCapacity>,
        [&QuadraticComparisonCapacity; 4], Result<SupportPredicates<'_, '_>>,
        [PointInput<'_, '_, '_>; 6], Option<PointInput<'_, '_, '_>>,
        [PrimitiveFragment<'_, '_, '_>; 2], [Result<()>; 3],
    )>();
    let extra = u64::try_from(outer + scan_bytes() + qualification).map_err(|_| overflow())?;
    geometry_bytes()?.checked_add(extra).ok_or_else(overflow)
}

/// 容量、结果和借用覆盖外层及实际核验入口。关系读取沿用共用事件存储和精确叶费用。
pub(super) fn geometry_bytes() -> Result<u64> {
    let event_phases = step::<EventEmbeddingCapacity, CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>, EventEmbeddingStorage<'_>>()
        + EventEmbeddingCapacity::fixed_control_bytes()
        // 共用识别过程持有轮廓、位长许可和账目借用，交还识别值后再统一封账。
        + size_of::<([&ResourceLedger; 4], [&[ContourInput<'_, '_, '_>]; 5], [usize; 12], [u64; 6], [Result<usize>; 3])>();
    let recognition = step::<ContourRelationCapacity, ContourRelationConclusion, ContourRelationStorage<'_>>()
        + size_of::<(
            [Result<ContourRelationConclusion>; 4], [Option<ContourRelationReport>; 3],
            [Option<Visit>; 4], Result<Option<[Visit; 2]>>, [PassageKey; 4],
            PointClassifier<'_, '_>, ExactNumbers<'_, '_>, Incidences<'_>,
            Option<FragmentIntersectionPoint<'_, '_, '_, '_, '_>>, [SupportPoint<'_>; 2],
            [Result<Ordering>; 4], [&mut [u32]; 6], [&mut [u64]; 4], [usize; 16],
        )>();
    let local = entry() + contour_event_storage_control_bytes() + event_phases + recognition
        + contour_event_geometry_control_bytes(true);
    bytes(local, contour_event_numeric_leaf_bytes().ok_or_else(overflow)?)
}

fn entry() -> usize {
    // 唯一账本及建立、取得、盘点、封闭的返回槽。取消状态按存在保守计入。
    let caller = size_of::<(
        ResourceLedger, Result<ResourceLedger>, [LedgerSnapshot; 2], [Result<()>; 3],
        BatchSize, Result<BatchSize>, CancellationState, [CancellationToken<'_>; 6],
    )>();
    // 同一时刻只有一笔申请正在取得或释放。含临时返回、锁定责任、完整布局、
    // TypedScratch 前缀借用和释放的配对指针／布局。逐批的活跃 owner 另计。
    let scratch = size_of::<(
        [Result<BudgetedScratch<'_, u64>>; 2], [Result<TypedScratch<u64>>; 2],
        [Option<PendingCharge<'_>>; 3], [Layout; 6], [usize; 12], [*const u8; 5],
        [&mut [u64]; 4], [Result<u64>; 2], [Result<()>; 2],
    )>();
    caller + scratch
}

fn step<Capacity, View, Storage>() -> usize {
    2 * size_of::<Capacity>() + size_of::<Result<Capacity>>()
        + size_of::<View>() + size_of::<Result<View>>() + 2 * size_of::<Storage>()
}

fn bytes(local: usize, numeric: u64) -> Result<u64> {
    let runtime = resource_entry_control_cost::<u32>()?;
    let local = u64::try_from(local).map_err(|_| overflow())?;
    runtime.checked_add(numeric).and_then(|n| n.checked_add(local)).ok_or_else(overflow)
}
