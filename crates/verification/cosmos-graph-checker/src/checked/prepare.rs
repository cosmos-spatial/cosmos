use cosmos_foundation::{Error, ErrorCode};
use cosmos_graph_schema::DirectedGraphSource;
use super::{CheckedDirectedTopology, PreparedDirectedTopology};

impl<'s, 'i, 'l> CheckedDirectedTopology<'s, 'i, 'l> {
    /// 核真实 Source 身份后，为同一 Frozen 取得共享控制；失败恢复完整原值。
    ///
    /// 错源 ContractMismatch 不申请控制，prepare 其他错误原样保持 Source、
    /// Frozen 与费用责任。成功只借 ledger；必须匹配消费完整返回后才能解除
    /// Source 借用。O(1) 库内控制，额外 O(1)；平台申请/释放无固定延迟。
    /// 调用者已规划 D/Q 与发布控制覆盖；无复制、重检、重绑或共享写入。
    pub fn try_prepare_for(self, expected: &DirectedGraphSource<'_>)
        -> core::result::Result<PreparedDirectedTopology<'l>, (Error, Self)>
    {
        let actual: *const DirectedGraphSource<'_> = self.source;
        let expected_ptr: *const DirectedGraphSource<'_> = expected;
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
                let assembled = PreparedDirectedTopology { owner: matched_owner };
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
