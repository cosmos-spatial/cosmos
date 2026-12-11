use cosmos_foundation::{CancellationToken,Error};
use super::{PreparedDirectedRenumberedGraph,DirectedRenumberedGraphResult,checked::observe};
impl PreparedDirectedRenumberedGraph<'_>{
    /// 最后取消裁决后唯一调用Runtime收口；成功后仅无失败包装，不作后处理。
    /// 失败保持完整Prepared；取消仅供终止清理，Runtime前件错误保留其恢复协议。
    /// O(1)控制，无申请/载荷复制/共享写，不退ClosedWithResult历史费用。
    pub fn finish_for_return(self,cancel:CancellationToken<'_>)
        ->core::result::Result<DirectedRenumberedGraphResult,(Error,Self)>{
        let observed=observe(cancel);
        if let Err(cancel_error)=observed{let cancel_failure=(cancel_error,self);return Err(cancel_failure);}
        let Self{owner}=self;let finished=owner.finish_for_return();
        match finished{
            Ok(matched_shared)=>{let assembled=DirectedRenumberedGraphResult{owner:matched_shared};Ok(assembled)},
            Err(matched_failure)=>{let(finish_error,recovered)=matched_failure;let restored=Self{owner:recovered};let failure=(finish_error,restored);Err(failure)}
        }
    }
}
