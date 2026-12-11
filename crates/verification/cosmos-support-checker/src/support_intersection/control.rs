use super::SupportIntersectionDimension;
use crate::{
    PublishedSupport, SupportEdge, SupportPoint, SupportRational,
    complete_events::{contour_event_geometry_control_bytes, contour_event_numeric_leaf_bytes},
    error::overflow, payload::Payload,
};
use cosmos_foundation::{CancellationState, CancellationToken, Result};
use cosmos_intersection::{
    FragmentBoundsSlot, FragmentCandidateCapacity, FragmentCandidateWorkspace,
    FragmentIntersection, FragmentPairCapacity, PrimitiveFragment,
};
use cosmos_memory::TypedScratch;
use cosmos_runtime::{BudgetedScratch, LedgerSnapshot, PendingCharge, ResourceLedger, resource_entry_control_cost};
use core::{alloc::Layout, mem::size_of, ops::ControlFlow};

/// 本次操作的定长控制与数值叶份额。批量描述符、轴秩、双树和幅值按实际槽申请计费。
pub(super) fn control_bytes() -> Result<u64> {
    // token 只持可选引用；空和非空 token 都单独按一份活跃取消状态计费。
    let entry = size_of::<(
        ResourceLedger, Result<ResourceLedger>, [LedgerSnapshot; 2],
        [CancellationToken<'_>; 8], [[&PublishedSupport; 2]; 3], [&ResourceLedger; 5],
        [Result<SupportIntersectionDimension>; 4], [Result<u64>; 3], [Result<()>; 3],
    )>() + size_of::<CancellationState>();
    // 回调沿扫描、树访问和单对求交同时活跃，任一时刻只借一份精确单对输出。
    let scan = size_of::<(
        [Result<FragmentCandidateCapacity>; 2], [FragmentCandidateWorkspace<'_>; 3],
        [Result<FragmentPairCapacity>; 2], Result<FragmentIntersection<'_, '_, '_, '_>>,
        [PrimitiveFragment<'_, '_, '_>; 4], [FragmentBoundsSlot; 2], [&mut [usize]; 4],
        [&[usize]; 4], [&[PrimitiveFragment<'_, '_, '_>]; 4], [&mut [u32]; 4],
        [Result<ControlFlow<()>>; 5], [Result<(usize, usize, u64)>; 2], [usize; 24],
    )>();
    // 扫描六列可同时存活；每次仅进行一笔申请或释放。
    let scratch = 6 * size_of::<BudgetedScratch<'_, u64>>() + size_of::<(
        [Result<BudgetedScratch<'_, u64>>; 2], [Result<TypedScratch<u64>>; 2],
        [Option<PendingCharge<'_>>; 3], [Layout; 6], [usize; 12], [*const u8; 5],
        [&mut [u64]; 4], [Result<u64>; 2], [Result<()>; 2],
    )>();
    let local = entry + input_control_bytes() + scan + scratch + contour_event_geometry_control_bytes(true);
    let local = u64::try_from(local).map_err(|_| overflow())?;
    let runtime = resource_entry_control_cost::<u32>()?;
    let leaf = contour_event_numeric_leaf_bytes().ok_or_else(overflow)?;
    runtime.checked_add(leaf).and_then(|bytes| bytes.checked_add(local)).ok_or_else(overflow)
}

/// 已发布点边投影共享控制，另计实际支持目录和输入绑定的固定借用。
pub(super) fn input_control_bytes() -> usize {
    use super::input::BoundSources;
    use cosmos_intersection::ContourInput;
    crate::projection_control_bytes() + size_of::<(
        Payload<'_>, Result<SupportEdge<'_>>, [Result<SupportPoint<'_>>; 2], [SupportRational<'_>; 3],
        [BoundSources<'_, '_, '_, '_, 2>; 3], [BoundSources<'_, '_, '_, '_, 1>; 2],
        [&[ContourInput<'_, '_, '_>]; 3], [&[&PublishedSupport]; 2], Result<usize>,
    )>()
}
