use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_index::U64KeySource;
use crate::common::observe;
use super::{SourceTreeCandidateView, SourceTreeLayout};

impl<'s, 'i, 'p, K> SourceTreeCandidateView<'s, 'i, 'p, K> {
    /// 先观察取消，再按真实来源长度建立布局并核 packed 精确字数。
    ///
    /// 取消为 Cancelled，布局不可表示为容量错误，短/长载荷均为
    /// CandidateRejected。空来源也完成取消与形状检查。成功只建立当前绑定：
    /// 正确长度的任意精确 u64 内容仍可读，不检查树、不签发资格，也不证明
    /// 未保存的生产历史。原生借用保持两输入，O(1)，无申请、扫描、回调或写入。
    pub fn from_packed(source: &'s U64KeySource<'i, K>, packed: &'p [u64], cancel: CancellationToken<'_>) -> Result<Self> {
        let observed = observe(cancel);
        observed?;
        let n = source.len();
        let requested = SourceTreeLayout::new(n);
        let layout = requested?;
        let layout_ref = &layout;
        let actual = packed.len();
        let expected = layout_ref.element_count();
        let invalid = actual != expected;
        if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
        let assembled = Self { source, layout, packed };
        Ok(assembled)
    }

    /// 只以实际 Source 对象身份核对；同长同值的外来源仍返回 ContractMismatch。
    /// O(1)，无申请、键读取、回调或共享写入；双方借用必须同时有效。
    pub fn check_source(&self, expected: &U64KeySource<'_, K>) -> Result<()> {
        let actual_ptr = self.source as *const U64KeySource<'_, K>;
        let expected_ptr = expected as *const U64KeySource<'_, K>;
        let same = core::ptr::eq(actual_ptr, expected_ptr);
        if !same { return Err(Error::new(ErrorCode::ContractMismatch)); }
        Ok(())
    }

    /// 返回候选节点数，O(1)，不赋予节点结构或来源覆盖资格。
    pub fn node_count(&self) -> usize { self.layout.right_start }
}
