use cosmos_foundation::{CancellationToken,Result};
use super::{DirectedRenumberedGraphResult,checked::observe};
impl DirectedRenumberedGraphResult{
    /// 先取消再真实可失败增持；不复制payload或申请control，失败保持原句柄。
    /// O(1)控制空间；底层CAS总次数无固定界，无unsafe或载荷写入。
    pub fn try_share(&self,cancel:CancellationToken<'_>)->Result<Self>{
        let observed=observe(cancel);observed?;let owner=&self.owner;let cloned=owner.try_clone();
        let matched=cloned?;let assembled=Self{owner:matched};Ok(assembled)
    }
}
