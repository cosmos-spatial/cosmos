use cosmos_foundation::{CancellationToken, Error};
use crate::common::observe;
use super::{PreparedDirectedTopology, DirectedTopologyResult};

impl PreparedDirectedTopology<'_> {
    /// 最后观察取消，随后执行唯一资源收口；成功后仅无失败地包装并返回。
    ///
    /// Cancelled 返回原 Prepared，仅用于本次终止清理，费用与责任保持。
    /// 仅未受理取消的 Runtime 拒绝可在修复前件后沿本次同一取消上下文/token
    /// 重试，不得换 token 绕过已受理取消。成功 ClosedWithResult 不退账，结果不再借 ledger。
    /// 调用前须结束其他临时责任；无重检、申请、回调、克隆或共享写入。
    /// O(1) 库内时间/额外空间，平台最终释放延迟无固定界。
    pub fn finish_for_return(self, token: CancellationToken<'_>)
        -> core::result::Result<DirectedTopologyResult, (Error, Self)>
    {
        let observed = observe(token);
        if let Err(cancel_error) = observed {
            let cancel_failure = (cancel_error, self);
            return Err(cancel_failure);
        }
        let Self { owner } = self;
        let finished = owner.finish_for_return();
        match finished {
            Ok(matched_shared) => {
                let assembled = DirectedTopologyResult { owner: matched_shared };
                Ok(assembled)
            }
            Err(matched_failure) => {
                let (finish_error, recovered) = matched_failure;
                let restored = Self { owner: recovered };
                let failure = (finish_error, restored);
                Err(failure)
            }
        }
    }
}
