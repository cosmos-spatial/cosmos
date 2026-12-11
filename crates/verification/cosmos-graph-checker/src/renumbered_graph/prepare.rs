use cosmos_foundation::{CancellationToken,Error,ErrorCode};
use cosmos_graph_schema::DirectedRenumberingRequest;
use super::{CheckedDirectedRenumberedGraph,PreparedDirectedRenumberedGraph,checked::observe};
impl<'q,'a,'i,'l> CheckedDirectedRenumberedGraph<'q,'a,'i,'l>{
    /// 先取消，再核同一Request对象；错请求不申请，失败完整恢复原Request/Frozen。
    /// 成功只借ledger，调用方须已释放全部scratch。O(1)控制，平台延迟不设界，
    /// 不复制载荷、不重签资格，无unsafe/回调/共享写；Cancelled仅供终止清理。
    pub fn try_prepare_for(self,expected:&DirectedRenumberingRequest<'a,'i>,cancel:CancellationToken<'_>)
        ->core::result::Result<PreparedDirectedRenumberedGraph<'l>,(Error,Self)>{
        let observed=observe(cancel);
        if let Err(cancel_error)=observed{let cancel_failure=(cancel_error,self);return Err(cancel_failure);}
        let actual=self.request as *const DirectedRenumberingRequest<'a,'i>;
        let expected_ptr=expected as *const DirectedRenumberingRequest<'a,'i>;let same=core::ptr::eq(actual,expected_ptr);
        if !same{let mismatch_error=Error::new(ErrorCode::ContractMismatch);let mismatch_failure=(mismatch_error,self);return Err(mismatch_failure);}
        let Self{request,candidate}=self;let prepared_result=candidate.try_prepare_shared();
        match prepared_result{
            Ok(matched_owner)=>{let assembled=PreparedDirectedRenumberedGraph{owner:matched_owner};Ok(assembled)},
            Err(matched_failure)=>{let(prepare_error,recovered)=matched_failure;let restored=Self{request,candidate:recovered};let failure=(prepare_error,restored);Err(failure)}
        }
    }
}
