use crate::{
    PublishedSupport, RawContourBatch,
    complete_events::{contour_event_geometry_control_bytes, contour_event_numeric_leaf_bytes, contour_event_storage_control_bytes},
    error::overflow, publish::{PreparedSupport, publication_control_bytes},
};
use cosmos_foundation::{CancellationState, CancellationToken, Result};
use cosmos_intersection::{
    CanonicalEdgeSlot, CanonicalSupport, CanonicalSupportCapacity, CanonicalSupportStorage,
    ContourInput, ExactPoint, FragmentIntersectionPoint, RationalCircleInput, SupportPieceSlot,
};
use cosmos_memory::TypedScratch;
use cosmos_numeric::QuadraticComparisonCapacity;
use cosmos_runtime::{
    BudgetedScratch, LedgerSnapshot, PendingCharge, ResourceLedger,
    resource_entry_control_cost, shared_result_control_cost,
};
use core::{alloc::Layout, cmp::Ordering, mem::size_of};

/// 批计量期间发布层保留的输入、取消和错误转交。地址表由计量器另计。
pub(super) fn preparation_bytes() -> Result<u64> {
    u64::try_from(size_of::<(
        [&[ContourInput<'_, '_, '_>]; 2], [CancellationToken<'_>; 2], [u64; 3], [Result<u64>; 2],
        Result<RawContourBatch<'_, '_, '_, '_>>, Result<PublishedSupport>, Result<()>,
    )>()).map_err(|_| overflow())
}

/// 同一次账目的固定控制按占用类型与活跃关系计量。批量槽、幅值和取得的共享块另计。
pub(crate) fn geometry_bytes() -> Result<u64> {
    // token 只保存可选引用。空和非空 token 都按一次活跃取消状态保守预留。
    let entry = size_of::<(
        ResourceLedger, Result<ResourceLedger>, [LedgerSnapshot; 2],
        RawContourBatch<'_, '_, '_, '_>, Result<RawContourBatch<'_, '_, '_, '_>>,
        [&RawContourBatch<'_, '_, '_, '_>; 3], [&ResourceLedger; 5],
        [&[ContourInput<'_, '_, '_>]; 5], [CancellationToken<'_>; 6],
        [Result<PreparedSupport<'_>>; 3], [Result<PublishedSupport>; 3], [Result<()>; 2],
        [usize; 12], [u64; 6], [Result<usize>; 3],
    )>() + size_of::<CancellationState>();
    // 任一时刻只在进入或退出一笔槽申请；持续存活的 owner 已向各阶段计入。
    let scratch = size_of::<(
        [Result<BudgetedScratch<'_, u64>>; 2], [Result<TypedScratch<u64>>; 2],
        [Option<PendingCharge<'_>>; 3], [Layout; 6], [usize; 12], [*const u8; 5],
        [&mut [u64]; 4], [Result<u64>; 2], [Result<()>; 2],
    )>();
    let local = entry + scratch + contour_event_storage_control_bytes()
        + contour_event_geometry_control_bytes(true) + canonical_control_bytes()
        + publication_control_bytes();
    let local = u64::try_from(local).map_err(|_| overflow())?;
    let runtime = resource_entry_control_cost::<u32>()?;
    let shared = shared_result_control_cost::<u32>()?;
    let leaf = contour_event_numeric_leaf_bytes().ok_or_else(overflow)?;
    runtime.checked_add(shared).and_then(|bytes| bytes.checked_add(leaf))
        .and_then(|bytes| bytes.checked_add(local)).ok_or_else(overflow)
}

fn canonical_control_bytes() -> usize {
    // 七份独占槽可同时存活。按两个规划、调用借用及返回槽覆盖派生入口；
    // 锚点构造与周序比较的精确算术复用共用几何和数值叶额度。
    7 * size_of::<BudgetedScratch<'_, u64>>() + size_of::<(
        [CanonicalSupportCapacity; 2], [Result<CanonicalSupportCapacity>; 2],
        [CanonicalSupportStorage<'_, '_, '_>; 2], QuadraticComparisonCapacity,
        CanonicalSupport<'_, '_, '_, '_>, Result<CanonicalSupport<'_, '_, '_, '_>>,
        [Option<ExactPoint<'_>>; 4], [Option<FragmentIntersectionPoint<'_, '_, '_, '_, '_>>; 4],
        [Option<RationalCircleInput<'_, '_, '_>>; 3], [Option<usize>; 2],
        [CanonicalEdgeSlot; 2], [SupportPieceSlot; 2], [&mut [u32]; 6], [&[usize]; 4],
        [Result<Ordering>; 6], [usize; 24],
    )>()
}
