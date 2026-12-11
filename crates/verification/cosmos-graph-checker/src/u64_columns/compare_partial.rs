use cosmos_foundation::{Error,ErrorCode,Result};
/// 独立精确Option比较：None/None不取底层载荷，Some值直接比较完整u64。
/// 不构造pair或调用Option Eq；不保持CandidateRejected。O(1)，无申请、
/// 共享状态或寿命延长；0/MAX均普通Some值。
pub(super) fn compare_partial(old:Option<u64>,new:Option<u64>)->Result<()>{
    match old {
        None=>match new {None=>Ok(()),Some(_)=>Err(Error::new(ErrorCode::CandidateRejected))},
        Some(old_value)=>match new {None=>Err(Error::new(ErrorCode::CandidateRejected)),Some(new_value)=>{
            let different=old_value!=new_value;
            if different{Err(Error::new(ErrorCode::CandidateRejected))}else{Ok(())}
        }},
    }
}