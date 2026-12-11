use cosmos_foundation::{CancellationToken, Error, ErrorCode, Result};
use cosmos_index::U64KeySource;
use crate::common::to_u64;
use super::{OwnedSourceTreeCandidateView, decode_owned_source_tree};
impl<'s, 'i, 'p, K> OwnedSourceTreeCandidateView<'s, 'i, 'p, K> {
    /// 完整解码后核实际 Source 数量；同长任意内容仍未认证。
    /// 取消/容量错误保持，数量失配 CandidateRejected；O(1)，无申请/写入。
    pub fn from_packed(source: &'s U64KeySource<'i, K>, packed: &'p [u64], token: CancellationToken<'_>) -> Result<Self> {
        let decoded = decode_owned_source_tree(packed, token);
        let parts = decoded?;
        let (layout, keys, _tree) = parts;
        let source_n = source.len();
        let keys_len = keys.len();
        let converted = to_u64(keys_len);
        let keys_n = converted?;
        let invalid = source_n != keys_n;
        if invalid { return Err(Error::new(ErrorCode::CandidateRejected)); }
        let assembled = Self { source, layout, packed };
        Ok(assembled)
    }
    /// 精确比较实际 Source 身份；同长同值外来源仍 ContractMismatch。
    /// O(1)，只比较薄指针，不申请、不读键或共享写。
    pub fn check_source(&self, expected: &U64KeySource<'_, K>) -> Result<()> {
        let actual_ptr = self.source as *const U64KeySource<'_, K>;
        let expected_ptr = expected as *const U64KeySource<'_, K>;
        let same = core::ptr::eq(actual_ptr, expected_ptr);
        if !same { return Err(Error::new(ErrorCode::ContractMismatch)); }
        Ok(())
    }
}
