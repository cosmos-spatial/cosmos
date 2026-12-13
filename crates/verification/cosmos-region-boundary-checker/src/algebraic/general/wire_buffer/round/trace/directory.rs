use super::PublishedAlgebraicRegion;
use crate::algebraic::AlgebraicBoundaryPieceView as View;
pub(super) use crate::algebraic::general::boundary_trace::{Storage, Table};

/// 正长解析子片，首尾按规范片的方向排列。仅在端点到达的材料不进入本段来源。
pub struct RoundBoundarySpan<'a> {
    /// 直接借用父片载体。只有细分端点才取自目录绑定的切点表。
    pub geometry: View<'a>,
    /// 覆盖整个开子片的原始出现号，严格递增。
    pub sources: &'a [u32],
}

/// 区域、来源和额外切点仅能由同一已核排列共同签发。
pub struct PublishedRoundUnionTrace(pub(super) Storage);

impl PublishedRoundUnionTrace {
    pub fn region(&self) -> &PublishedAlgebraicRegion { &self.0.region }
    pub fn into_region(self) -> PublishedAlgebraicRegion { self.0.region }
    /// 库内句柄登记用的完整物理范围。前四项固定为区域，其后依次为来源目录和切点。
    /// 每份冻结载荷包含数据和共享控制。缺项保留空范围，地址只在当前持有期间有效。
    /// O(1) 只读，无申请。地址换算失败沿用底层容量错误。
    pub fn borrowed_allocation_ranges(&self) -> cosmos_foundation::Result<[[usize; 2]; 8]> {
        self.0.borrowed_allocation_ranges()
    }

    pub fn span_count(&self, piece: usize) -> Option<usize> { self.0.span_count(piece) }

    pub fn span(&self, piece: usize, index: usize) -> Option<RoundBoundarySpan<'_>> {
        let (geometry,sources) = self.0.span_data(piece,index)?;
        Some(RoundBoundarySpan { geometry,sources })
    }
}
