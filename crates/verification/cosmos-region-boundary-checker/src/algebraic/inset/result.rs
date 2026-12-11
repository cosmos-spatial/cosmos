use crate::algebraic::{AlgebraicPoint, PublishedAlgebraicRegion};
use cosmos_memory::Frozen;
use cosmos_runtime::BudgetedBuffer;

/// 闭内缩仅剩的非零线段。端点按精确字典序返回。
#[derive(Clone, Copy)]
pub struct AlgebraicClosedSegment([AlgebraicPoint; 2]);

impl AlgebraicClosedSegment {
    pub(super) fn new(endpoints: [AlgebraicPoint; 2]) -> Self { Self(endpoints) }

    /// 两个不同的精确端点。
    pub fn endpoints(self) -> [AlgebraicPoint; 2] { self.0 }
}

/// 已核验的闭圆盘内缩。低维对象各自持有精确坐标。
pub enum PublishedConvexInset {
    Empty,
    Point(AlgebraicPoint),
    Segment(AlgebraicClosedSegment),
    Area(PublishedAlgebraicRegion),
}

pub(super) enum Pending<'l> {
    Empty,
    Point(AlgebraicPoint),
    Segment(AlgebraicClosedSegment),
    Area(BudgetedBuffer<'l, u64, Frozen>),
}
