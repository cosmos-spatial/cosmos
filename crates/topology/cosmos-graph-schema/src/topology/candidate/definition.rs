use cosmos_foundation::{Error, ErrorCode, Result};
use crate::DirectedGraphSource;
use super::super::DirectedTopologyCsrLayout;

/// 精确形状可读的未认证拓扑候选；同时借用真实 Source 和已初始化 packed。
///
/// 解码只证长度、布局及头部，不证端点一致、偏移单调、行归属、覆盖或顺序。
/// 活跃借用阻止来源移动及 packed 改写；结束后原缓冲可复用。本类型不拥有
/// 资源、不永久封存、不签发 Checker、已检交接或发布资格。
pub struct TopologyCsrCandidateView<'s, 'i, 'p> {
    pub(super) source: &'s DirectedGraphSource<'i>,
    pub(super) layout: DirectedTopologyCsrLayout,
    pub(super) packed: &'p [u64],
}

impl TopologyCsrCandidateView<'_, '_, '_> {
    /// 只核同一实际 Source 对象；同长、同值或相同类型均不能替代身份。
    /// 错来源返回 ContractMismatch，O(1)，无申请、解引用裸指针、回调或写入。
    pub fn check_source(&self, expected: &DirectedGraphSource<'_>) -> Result<()> {
        let actual: *const DirectedGraphSource<'_> = self.source;
        let expected: *const DirectedGraphSource<'_> = expected;
        let same = core::ptr::eq(actual, expected);
        if same { Ok(()) } else { Err(Error::new(ErrorCode::ContractMismatch)) }
    }
}
