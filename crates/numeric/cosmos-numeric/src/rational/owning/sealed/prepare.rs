//! Checked到Prepared只消费同块，完整恢复所有元数据和费用责任。
use cosmos_foundation::{CancellationToken,Error};
use crate::common::observe;
use super::{CheckedPacked,PreparedRational};
impl<'l> CheckedPacked<'l> {
    /// 先取消再取得control；失败返回同一完整Self，调用方负责终止清理。
    /// O(1)库内控制，平台申请无固定延迟；仅借原ledger，无共享可写状态。
    pub(in crate::rational::owning) fn try_prepare(self,cancel:CancellationToken<'_>)
        ->core::result::Result<PreparedRational<'l>,(Error,Self)> {
        let r=observe(cancel); let ()=match r {Ok(m)=>m,Err(e)=>return Err((e,self))};
        let Self {owner,sign,numerator_used,denominator_used}=self;
        let r=owner.try_prepare_shared(); let owner=match r {Ok(m)=>m,Err(pair)=>{
            let (e,owner)=pair; let restored=Self {owner,sign,numerator_used,denominator_used}; return Err((e,restored));
        }};
        let prepared=PreparedRational {owner,sign,numerator_used,denominator_used}; Ok(prepared)
    }
}
