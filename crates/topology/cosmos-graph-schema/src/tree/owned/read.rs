use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use crate::{SourceTreeCandidateView, common::read64};
use super::OwnedSourceTreeCandidateView;
impl<'s, 'i, 'p, K> OwnedSourceTreeCandidateView<'s, 'i, 'p, K> {
    /// 按原出现序号精确读同块键；越界 IIV，O(1)，无申请或资格。
    pub fn key_value(&self, index: usize) -> Result<u64> {
        let tree_start = self.layout.tree_start();
        let count = tree_start - 1;
        let invalid = index >= count;
        if invalid { return Err(Error::new(ErrorCode::InternalInvariantViolation)); }
        let absolute = index + 1;
        let packed = self.packed;
        read64(packed, absolute)
    }
    /// 仅从同一实际块树尾形成旧未认证 View，不自引用、不复制认证。
    /// 返回借用由原 Source/packed 保持；O(1)，取消保持，无申请或写入。
    pub fn tree_view(&self, token: CancellationToken<'_>) -> Result<SourceTreeCandidateView<'s, 'i, 'p, K>> {
        let start = self.layout.tree_start();
        let packed = self.packed;
        let range = start..;
        let found = packed.get(range);
        let tree = match found { Some(value) => value, None => return Err(Error::new(ErrorCode::InternalInvariantViolation)) };
        SourceTreeCandidateView::from_packed(self.source, tree, token)
    }
}
