//! 最后取消和唯一资源发布；成功后只有无失败包装与返回。
use cosmos_foundation::{CancellationToken,Error};
use crate::common::observe;
use super::{PreparedRational,Rational};
impl<'l> PreparedRational<'l> {
    /// 调用方先结束其他临时责任；最后观察取消，唯一调用Runtime finish。
    /// 失败完整恢复Self且账目保持；已取消后只允许终止清理，不换token重试。
    /// 成功与输入/ledger/token独立；O(1)，无申请/回调/共享可写状态。
    pub fn finish_for_return(self,cancel:CancellationToken<'_>)->core::result::Result<Rational,(Error,Self)> {
        let r=observe(cancel); let ()=match r {Ok(m)=>m,Err(e)=>return Err((e,self))};
        let Self {owner,sign,numerator_used,denominator_used}=self;
        let r=owner.finish_for_return(); let owner=match r {Ok(m)=>m,Err(pair)=>{
            let (e,owner)=pair; let restored=Self {owner,sign,numerator_used,denominator_used}; return Err((e,restored));
        }};
        let value=Rational {owner,sign,numerator_used,denominator_used}; Ok(value)
    }
}
