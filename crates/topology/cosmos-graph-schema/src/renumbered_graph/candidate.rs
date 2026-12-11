use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use crate::{DirectedTopologyCsrLayout, common::{observe, read64}};
use super::DirectedRenumberedGraphLayout;

/// 仅形状检查的完整23段只读片；不证明字段保持、拓扑或发布资格。
/// 所有accessor返回底层片寿命，不借自身地址；没有可写/任意签发出口。
pub struct DirectedRenumberedGraphCandidateView<'p> {
    pub(super) packed: &'p [u64],
    pub(super) layout: DirectedRenumberedGraphLayout,
}
impl<'p> DirectedRenumberedGraphCandidateView<'p> {
    /// 先取消，再核头和metadata存在，受检规划并拒绝任何短块/尾随字。
    /// n/m/LV/LE不可表示为容量错，形状错CandidateRejected；r允许u64::MAX。
    /// 精确整数，O(1)时间/控制，无申请、输入写入、unsafe或并发状态。
    pub fn from_packed(packed: &'p [u64], cancel: CancellationToken<'_>) -> Result<Self> {
        let operation = observe(cancel); operation?;
        let mut actual = packed.len(); let mut invalid = actual < 2;
        if invalid { let error = Error::new(ErrorCode::CandidateRejected); return Err(error); }
        let mut numeric = read64(packed, 0); let n = numeric?;
        numeric = read64(packed, 1); let m = numeric?;
        let prefix_result = DirectedTopologyCsrLayout::new(n, m); let prefix = prefix_result?;
        let prefix_ref = &prefix; let base = prefix_ref.element_count();
        invalid = actual < base;
        if invalid { let error = Error::new(ErrorCode::CandidateRejected); return Err(error); }
        invalid = actual - base < 3;
        if invalid { let error = Error::new(ErrorCode::CandidateRejected); return Err(error); }
        numeric = read64(packed, base); let r = numeric?;
        let mut index = base + 1; numeric = read64(packed, index); let lv = numeric?;
        index += 1; numeric = read64(packed, index); let le = numeric?;
        let _ = r;
        let planned = DirectedRenumberedGraphLayout::new(n, m, lv, le); let layout = planned?;
        let layout_ref = &layout; let expected = layout_ref.element_count(); actual = packed.len();
        invalid = actual != expected;
        if invalid { let error = Error::new(ErrorCode::CandidateRejected); return Err(error); }
        let assembled = Self { packed, layout }; Ok(assembled)
    }
    pub fn shape(&self) -> Result<(u64, u64, u64, u64, u64)> {
        let header_result = self.header(); let header = header_result?;
        let meta_result = self.metadata(); let meta = meta_result?;
        let mut numeric = read64(header, 0); let n = numeric?;
        numeric = read64(header, 1); let m = numeric?;
        numeric = read64(meta, 0); let r = numeric?;
        numeric = read64(meta, 1); let lv = numeric?;
        numeric = read64(meta, 2); let le = numeric?;
        let assembled = (n, m, r, lv, le); Ok(assembled)
    }
}
