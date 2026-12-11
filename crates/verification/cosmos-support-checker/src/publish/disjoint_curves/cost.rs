use super::{Payload, Shape, Vertex, Writer};
use crate::{CheckedEventEmbedding, PreparedSupport, SupportCarrier, SupportEdge, SupportPoint, SupportRational, SupportSubinterval};
use cosmos_foundation::{CancellationToken, Result};
use cosmos_intersection::{CanonicalCarrier, EventMerge, EventEdgeView, EventSourceView, FragmentIntersectionPoint, PrimitiveFragment, SupportPredicates};
use cosmos_memory::{BufferLayout, Frozen, LoanBuffer};
use cosmos_numeric::QuadraticComparisonCapacity;
use cosmos_runtime::{BudgetedBuffer, BudgetedScratch, ResourceLedger};
use core::mem::size_of;

/// 快路写入及独立读取冻结载荷的固定控制。待返回载荷和实际槽向同一本账动态计量。
pub(crate) fn disjoint_curve_control_bytes() -> usize {
    let wrapper = size_of::<(
        [Result<Option<PreparedSupport<'_>>>; 3], [&CheckedEventEmbedding<'_, '_, '_, '_, '_, '_>; 4],
        [&EventMerge<'_, '_, '_, '_, '_>; 4], [&ResourceLedger; 4], [CancellationToken<'_>; 5],
        [Result<Option<(BudgetedScratch<'_, Vertex>, Shape, usize)>>; 2], [Shape; 3],
        [BufferLayout<u32>; 2], BudgetedBuffer<'_, u32, Frozen>, LoanBuffer<'_, u32>, [usize; 12],
    )>();
    let build = size_of::<(
        [BudgetedScratch<'_, Vertex>; 3], [&[Vertex]; 4], [&mut [Vertex]; 2], [Vertex; 4], [Writer<'_, '_>; 2],
        [Option<&mut [u32]>; 2], [Result<SupportCarrier<'_>>; 2], [Result<SupportPoint<'_>>; 4],
        [Result<EventEdgeView>; 2], [PrimitiveFragment<'_, '_, '_>; 2], [Result<usize>; 5], [usize; 20],
    )>();
    let check = size_of::<(
        [BudgetedScratch<'_, Option<usize>>; 4], [&mut [Option<usize>]; 4], [Payload<'_>; 4],
        [Result<SupportPoint<'_>>; 4], [Result<SupportEdge<'_>>; 3], [Result<SupportSubinterval<'_>>; 3],
        [Result<EventEdgeView>; 2], [Result<EventSourceView>; 2], [Result<SupportCarrier<'_>>; 2],
        [SupportRational<'_>; 6], [Option<FragmentIntersectionPoint<'_, '_, '_, '_, '_>>; 2],
        [&[u32]; 10], [usize; 28], [Result<()>; 4],
    )>();
    let order = size_of::<(
        [BudgetedScratch<'_, [usize; 2]>; 2], [BudgetedScratch<'_, usize>; 2], BudgetedScratch<'_, u32>,
        [Result<QuadraticComparisonCapacity>; 2], [Result<SupportPredicates<'_, '_>>; 2],
        [Result<CanonicalCarrier<'_, '_, '_>>; 4], [Result<core::cmp::Ordering>; 4],
        [Result<EventEdgeView>; 4], [&[[usize; 2]]; 3], [&[usize]; 4], [usize; 22],
        [CancellationToken<'_>; 4], [Result<()>; 4],
    )>();
    wrapper + order + build.max(check)
}
