use cosmos_foundation::{CancellationToken, Error};
use crate::common::observe;
use super::{PreparedOwnedSourceTree, OwnedSourceTreeResult};
impl<K> PreparedOwnedSourceTree<'_, K> {
    /// 最后观察同一取消上下文，随后唯一 Runtime 收口；成功只无失败包装返回。
    /// Cancelled返回同P仅供清理；未受理取消的Runtime前件错误可修复后重试。
    /// 失败恢复完整owner，成功不退历史账；O(1)控制/空间，无申请/重检/共享写。
    pub fn finish_for_return(self, token: CancellationToken<'_>)
        -> core::result::Result<OwnedSourceTreeResult<K>, (Error, Self)>
    {
        let observed = observe(token);
        if let Err(cancel_error) = observed {
            let cancel_failure = (cancel_error, self);
            return Err(cancel_failure);
        }
        let Self { owner, marker } = self;
        let finished = owner.finish_for_return();
        match finished {
            Ok(matched_shared) => {
                let assembled = OwnedSourceTreeResult { owner: matched_shared, marker };
                Ok(assembled)
            }
            Err(matched_failure) => {
                let (finish_error, recovered) = matched_failure;
                let restored = Self { owner: recovered, marker };
                let failure = (finish_error, restored);
                Err(failure)
            }
        }
    }
}
