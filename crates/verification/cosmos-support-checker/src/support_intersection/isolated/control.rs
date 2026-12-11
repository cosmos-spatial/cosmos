use super::payload::{ContactPayload, FrozenContacts, PreparedContacts, PublishedSupportContacts};
use crate::{
    CheckedEventEmbedding, EventEmbeddingCapacity, EventEmbeddingStorage, PublishedSupport,
    SupportPoint, SupportRational, encode::Writer, error::overflow, raw_publish::geometry_bytes,
    support_intersection::control::input_control_bytes,
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{
    ContourInput, EventEdgeView, EventSourceView, FragmentIntersectionPoint, PointSources,
    PrimitiveFragment,
};
use cosmos_memory::{BufferLayout, LoanBuffer};
use cosmos_runtime::{BudgetedScratch, ResourceLedger};
use core::mem::size_of;

/// 共用完整事件、几何核验、槽申请和 Runtime 发布的固定费用，另计本入口的活跃控制。
/// 重借、候选、点目录和实际检查区的批量容量由同一账目另计。
pub(super) fn control_bytes() -> Result<u64> {
    let entry = size_of::<(
        [[&PublishedSupport; 2]; 5], [CancellationToken<'_>; 7], [&ResourceLedger; 6],
        [Result<PreparedContacts<'_>>; 4], [Result<PublishedSupportContacts>; 3],
        [&[PrimitiveFragment<'_, '_, '_>]; 4], [&[ContourInput<'_, '_, '_>]; 4],
        BudgetedScratch<'_, ContourInput<'_, '_, '_>>,
        Result<BudgetedScratch<'_, ContourInput<'_, '_, '_>>>,
        [ContourInput<'_, '_, '_>; 2], [usize; 14], [Result<()>; 4],
    )>();
    let payload = size_of::<(
        [FrozenContacts<'_>; 2], Result<FrozenContacts<'_>>, BufferLayout<u32>,
        LoanBuffer<'_, u32>, [&mut [u32]; 3], [Writer<'_, '_>; 2], ContactPayload<'_>,
    )>();
    let select = size_of::<(
        BudgetedScratch<'_, bool>, Result<BudgetedScratch<'_, bool>>, [&[bool]; 4],
        [&mut [bool]; 2], Option<PointSources<'_>>, Option<EventEdgeView>, [usize; 18],
        [Option<FragmentIntersectionPoint<'_, '_, '_, '_, '_>>; 2], [SupportPoint<'_>; 2],
    )>();
    let embedding = size_of::<(
        [EventEmbeddingCapacity; 2], [Result<EventEmbeddingCapacity>; 2],
        [EventEmbeddingStorage<'_>; 2], [BudgetedScratch<'_, u64>; 2],
        [Result<CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>>; 2],
    )>() + EventEmbeddingCapacity::fixed_control_bytes();
    let check = size_of::<(
        BudgetedScratch<'_, [bool; 3]>, Result<BudgetedScratch<'_, [bool; 3]>>,
        [&[[bool; 3]]; 3], [&mut [[bool; 3]]; 3], Option<EventSourceView>, Option<EventEdgeView>,
        [Option<FragmentIntersectionPoint<'_, '_, '_, '_, '_>>; 2], [Result<SupportPoint<'_>>; 2],
        [SupportRational<'_>; 4], [&[u32]; 8], [usize; 16],
    )>();
    let local = entry + input_control_bytes() + payload + select.max(embedding).max(check);
    geometry_bytes()?.checked_add(u64::try_from(local).map_err(|_| overflow())?).ok_or_else(overflow)
}
