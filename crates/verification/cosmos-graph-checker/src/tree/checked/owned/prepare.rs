use core::marker::PhantomData;
use cosmos_foundation::{Error, ErrorCode};
use cosmos_index::U64KeySource;
use super::{CheckedOwnedSourceTree, PreparedOwnedSourceTree};
impl<'s, 'i, 'l, K> CheckedOwnedSourceTree<'s, 'i, 'l, K> {
    /// 先核真实来源身份，再为同一 Frozen 准备共享控制；失败恢复完整 self。
    /// 错源（含空）优先 ContractMismatch且不申请；其他错误保留原来源、
    /// 块与责任。完整返回消费后成功 P 才解除 Source 依赖；O(1)控制/空间，
    /// 平台延迟无固定界，无复制、重检、重绑或共享写。
    pub fn try_prepare_for(self, expected: &U64KeySource<'_, K>)
        -> core::result::Result<PreparedOwnedSourceTree<'l, K>, (Error, Self)>
    {
        let actual = self.source as *const U64KeySource<'_, K>;
        let expected_ptr = expected as *const U64KeySource<'_, K>;
        let same = core::ptr::eq(actual, expected_ptr);
        if !same {
            let mismatch_error = Error::new(ErrorCode::ContractMismatch);
            let mismatch_failure = (mismatch_error, self);
            return Err(mismatch_failure);
        }
        let Self { source, candidate } = self;
        let prepared_result = candidate.try_prepare_shared();
        match prepared_result {
            Ok(matched_owner) => {
                let marker = PhantomData;
                let assembled = PreparedOwnedSourceTree { owner: matched_owner, marker };
                Ok(assembled)
            }
            Err(matched_failure) => {
                let (prepare_error, recovered) = matched_failure;
                let restored = Self { source, candidate: recovered };
                let failure = (prepare_error, restored);
                Err(failure)
            }
        }
    }
}
