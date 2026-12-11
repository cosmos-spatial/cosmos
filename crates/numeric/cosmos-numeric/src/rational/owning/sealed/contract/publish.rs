//! 创建宿主只负责真实夹具资源，生产Prepared负责最后发布。
use cosmos_foundation::{CancellationState,Result};
use cosmos_runtime::ResourceLedger;
use crate::{IntegerSign,natural_from_canonical_limbs,integer_from_parts,common::observe};
use super::{plan::{publish_borrowed,publish_plan},finish::{finish_prepared,PO},super::super::prepare::prepare_rational_result};

macro_rules! publish_body {
    ($name:ident,$state:ident,$cancel:stmt) => {
        /// 两输入完整片及state须不交；入口取消先于任何账目/申请。
        /// 准备返回不借输入，输入描述对象结束后才最终finish；失败释放再seal。
        pub(super) fn $name(n:&[u32],ns:IntegerSign,d:&[u32],ds:IntegerSign,$state:&CancellationState,shortfall:u64)->Result<PO> {
            let token=$state.token();take!(observe(token));
            let n_value=take!(natural_from_canonical_limbs(n,token));let d_value=take!(natural_from_canonical_limbs(d,token));
            let n_value=take!(integer_from_parts(ns,n_value,token));let d_value=take!(integer_from_parts(ds,d_value,token));
            let nr=&n_value;let dr=&d_value;let borrowed=take!(publish_borrowed(n,d));
            let plan=take!(publish_plan(nr,dr,borrowed,shortfall));let (b,e,r,l)=plan;
            let ledger=take!(ResourceLedger::new(b,e,r,l));let ledger_ref=&ledger;
            let prepared=prepare_rational_result(nr,dr,ledger_ref,token);
            drop(n_value);drop(d_value);
            $cancel
            let outcome=take!(finish_prepared(prepared,ledger_ref,token));Ok(outcome)
        }
    };
}
publish_body!(publish_host,state,{});
publish_body!(publish_after_prepare_cancel_host,state,{state.request_cancel();});
