use cosmos_foundation::{Error, ErrorCode, Result};
use cosmos_index::U64KeySource;
use super::CheckedSourceTree;

impl<K> CheckedSourceTree<'_, '_, '_, K> {
    /// 核真实 Source 对象身份后借出同一 Frozen 的完整初始化载荷。
    ///
    /// 同长等值乃至空外 Source 均 ContractMismatch；共享借用绑定 &self，
    /// 禁止活跃读取期间移动/销毁 owner。原始 u64 不赋予节点 Position。
    /// O(1) 时间/空间，无申请、重检、共享写、来源 getter 或发布。
    pub fn packed_for(&self, expected: &U64KeySource<'_, K>) -> Result<&[u64]> {
        let actual_ptr = self.source as *const U64KeySource<'_, K>;
        let expected_ptr = expected as *const U64KeySource<'_, K>;
        let same = core::ptr::eq(actual_ptr, expected_ptr);
        if !same { return Err(Error::new(ErrorCode::ContractMismatch)); }
        let owner_ref = &self.candidate;
        let packed = owner_ref.as_slice();
        Ok(packed)
    }
}
