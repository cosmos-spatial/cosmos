use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use crate::DirectedGraphSource;
use crate::common::{observe, read64};
use super::{TopologyCsrCandidateView, super::DirectedTopologyCsrLayout};

impl<'s, 'i, 'p> TopologyCsrCandidateView<'s, 'i, 'p> {
    /// 入口取消后，按 Source 的真实 n/m 规划并核精确长度与两个头部。
    ///
    /// 形状或头部不同返回 CandidateRejected，布局不可表示返回容量错误；
    /// 空图也是 [0,0,0]。成功只得到可读原值，内容错误的 CSR 仍可解码，
    /// 须后继独立 Checker 拒绝。O(1)，无申请、扫描、回调、panic 或共享写入；
    /// 输入引用的原生寿命同时约束返回 view。
    pub fn from_packed(source: &'s DirectedGraphSource<'i>, packed: &'p [u64], cancel: CancellationToken<'_>) -> Result<Self> {
        let observed = observe(cancel);
        observed?;
        let vertices = source.vertex_domain();
        let edges = source.edge_domain();
        let n = vertices.len();
        let m = edges.len();
        let requested = DirectedTopologyCsrLayout::new(n, m);
        let layout = requested?;
        let actual = packed.len();
        let expected = layout.element_count();
        let mut invalid = actual != expected;
        if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
        let mut numeric = read64(packed, 0);
        let vertex_header = numeric?;
        numeric = read64(packed, 1);
        let edge_header = numeric?;
        invalid = vertex_header != n;
        if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
        invalid = edge_header != m;
        if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
        let assembled = Self { source, layout, packed };
        Ok(assembled)
    }
}
