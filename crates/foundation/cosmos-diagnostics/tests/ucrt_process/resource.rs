//! 真实 ResourceLedger 准入/封闭宿主；无动态输出块、无多余 owner。

use cosmos_foundation::{Error,ErrorCode,Result,checked::{checked_usize_to_u64,checked_add,checked_sub}};
use cosmos_runtime::{ResourceLedger,LedgerSnapshot,LedgerState,resource_entry_control_cost};
use cosmos_diagnostics::{StderrOutcome,try_write_preformed_record};
use super::{cost::host_static_control_cost,fixture_error::FixtureError};

#[derive(Debug)]
pub struct HostOutput {
    pub original:Error,
    pub output:Option<StderrOutcome>,
    pub resources:Option<LedgerSnapshot>,
    pub diagnostic_error:Option<Error>,
}

pub fn not_started(original:Error,diagnostic_error:Error)->HostOutput {
    let output=None;
    let resources=None;
    let diagnostic_error=Some(diagnostic_error);
    let result=HostOutput {original,output,resources,diagnostic_error};
    result
}

pub fn finish(original:Error,output:StderrOutcome,ledger:&ResourceLedger)->HostOutput {
    let seal_result=ledger.seal();
    let snapshot=ledger.snapshot();
    let diagnostic_error=match seal_result {Ok(())=>None,Err(error)=>Some(error)};
    let output=Some(output);
    let resources=Some(snapshot);
    let result=HostOutput {original,output,resources,diagnostic_error};
    result
}

/// # Safety
/// 测试子进程已核实际八导入及具名 CRT；首次 IO 前固定窄 binary 流/缓冲，
/// 全程不改 new-mode/handler/流/描述符，借用跨实际同步输出至解锁。
/// 预算只覆盖受控源码对象和借用字节，不代替此宿主前件。
pub unsafe fn run_host(bytes:&[u8],original:Error,shortfall:u64)->HostOutput {
    let length=bytes.len();
    let mut checked=checked_usize_to_u64(length);
    let failure:Error;
    let Some(borrowed)=checked else {
        failure=Error::new(ErrorCode::RepresentationCapacityExceeded);
        return not_started(original,failure);
    };
    let Some(static_control)=(const {host_static_control_cost()}) else {
        failure=Error::new(ErrorCode::RepresentationCapacityExceeded);
        return not_started(original,failure);
    };
    let query_result=resource_entry_control_cost::<u8>();
    let runtime_bound=match query_result {Ok(value)=>value,Err(query_error)=>return not_started(original,query_error)};
    checked=checked_add(static_control,runtime_bound);
    let Some(control)=checked else {
        failure=Error::new(ErrorCode::RepresentationCapacityExceeded);
        return not_started(original,failure);
    };
    checked=checked_add(borrowed,control);
    let Some(limit)=checked else {
        failure=Error::new(ErrorCode::RepresentationCapacityExceeded);
        return not_started(original,failure);
    };
    checked=checked_sub(limit,shortfall);
    let Some(reserved)=checked else {
        failure=Error::new(ErrorCode::BudgetExceeded);
        return not_started(original,failure);
    };
    let created=ResourceLedger::new(borrowed,control,reserved,limit);
    let ledger=match created {Ok(value)=>value,Err(create_error)=>return not_started(original,create_error)};
    let ledger_ref=&ledger;
    // Safety：函数调用者承担完整 CRT 前件；成功准入后仅执行一次后端。
    let output=unsafe {try_write_preformed_record(bytes)};
    let result=finish(original,output,ledger_ref);
    result
}

pub fn verify(bytes:&[u8],original:Error,expected:Option<StderrOutcome>,value:&HostOutput)->Result<String> {
    if value.original!=original {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    if value.output!=expected {return Err(Error::new(ErrorCode::CandidateRejected));}
    if expected.is_none() {
        if value.resources.is_some() || value.diagnostic_error!=Some(Error::new(ErrorCode::BudgetExceeded)) {
            return Err(Error::new(ErrorCode::InternalInvariantViolation));
        }
    } else {
        let e=host_static_control_cost().ok_or_else(||Error::new(ErrorCode::RepresentationCapacityExceeded))?+resource_entry_control_cost::<u8>()?;
        let b=bytes.len() as u64;
        if value.diagnostic_error.is_some() || value.resources!=Some(LedgerSnapshot {
            state:LedgerState::Sealed,borrowed:b,exit:e,used:e,pending:0,reserved:b+e,high_water:b+e,limit:b+e
        }) {return Err(Error::new(ErrorCode::InternalInvariantViolation));}
    }
    Ok(format!("original={:?}; output={:?}; resources={:?}; diagnostic_error={:?}",value.original,value.output,value.resources,value.diagnostic_error))
}

pub fn checked_report(bytes:&[u8],original:Error,expected:Option<StderrOutcome>,value:&HostOutput)->core::result::Result<String,FixtureError> {
    verify(bytes,original,expected,value).map_err(|_|FixtureError::Resource)
}
