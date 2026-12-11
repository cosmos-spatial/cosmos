use super::super::{control, payload::PreparedContacts};
use super::{PublishedOrdinarySupportIntersection, curves::selection_control_bytes};
use crate::{
    PreparedSupport, ProjectionEdge, PublishedSupport, SupportPoint, SupportRational, error::overflow,
    projection_control_bytes, publish::disjoint_curve_control_bytes, raw_publish::contour_support_control_bytes,
    support_intersection::regular::coverage_control_bytes,
};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{EventEdgeView, EventSourceView, FragmentIntersectionPoint, PrimitiveFragment, QuadraticInputLimbs};
use cosmos_runtime::{ResourceLedger, two_shared_results_control_cost};
use core::mem::size_of;

/// 原事件及孤点载荷在共边投影和第二阶段规范化期间仍然存活。各套实际暂存
/// 分别动态登记。这里只预留活跃的固定控制，以及两载荷最终原子移交。
pub(super) fn control_bytes() -> Result<u64> {
    let local = size_of::<(
        [[&PublishedSupport; 2]; 4], [CancellationToken<'_>; 5], [&ResourceLedger; 5],
        [Result<(PreparedSupport<'_>, PreparedContacts<'_>)>; 3],
        [Result<PublishedOrdinarySupportIntersection>; 2], [Result<usize>; 6], [usize; 18], [u64; 12],
        [ProjectionEdge<'_>; 2], [PrimitiveFragment<'_, '_, '_>; 2],
        [&[PrimitiveFragment<'_, '_, '_>]; 6], [Result<[QuadraticInputLimbs<'_>; 2]>; 2],
        [Result<EventSourceView>; 2], [Result<EventEdgeView>; 2], [SupportPoint<'_>; 2],
        [SupportRational<'_>; 6], [FragmentIntersectionPoint<'_, '_, '_, '_, '_>; 2], [Result<()>; 4],
    )>();
    [control::control_bytes()?, contour_support_control_bytes()?, two_shared_results_control_cost::<u32>()?,
        (local + projection_control_bytes() + selection_control_bytes() + coverage_control_bytes().max(disjoint_curve_control_bytes())) as u64]
        .into_iter().try_fold(0u64, |total, term| total.checked_add(term).ok_or_else(overflow))
}
