//! AR/AO只保留成功模式及调用方外层两Y；宏直接返回match，不保存第三Y。
macro_rules! take {
    ($call:expr) => {{let result=$call;match result {Ok(matched)=>matched,Err(error)=>return Err(error)}}};
}
macro_rules! checked {
    ($call:expr) => {{let result=$call;match result {Some(matched)=>matched,None=>return Err(cosmos_foundation::Error::new(cosmos_foundation::ErrorCode::RepresentationCapacityExceeded))}}};
}
macro_rules! take_gate {
    ($call:expr,$ledger:expr) => {{let result=$call;match result {Ok(matched)=>matched,Err(error)=>return crate::rational::owning::sealed::contract::stage_finish::failed_gate(error,$ledger)}}};
}
