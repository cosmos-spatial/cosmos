//! 唯一const项表及P15实际业务报价；没有运行期静态数组或三元组。
use cosmos_foundation::{Error, ErrorCode, checked::checked_add};
use cosmos_diagnostics::{Module, Site, Position, Trigger};
use crate::rational_owning_control_cost;
use super::{frames, support::{frame, called}};
use super::super::types::{CreationResult, RationalCreationFailure};

/// 22个H严格求和、15个子链严格max、最后受检H+K；非主导未知也拒绝。
/// 只用于const，O(22+15)时间/O(1)额外空间，不生成运行期状态或业务错误。
const fn combine_creation_static(held: &[Option<u64>;22], called: &[Option<u64>;15]) -> Option<(u64,u64,u64)> {
    let h = match frame(&[(1,held[0]),(1,held[1]),(1,held[2]),(1,held[3]),(1,held[4]),(1,held[5]),
        (1,held[6]),(1,held[7]),(1,held[8]),(1,held[9]),(1,held[10]),(1,held[11]),(1,held[12]),(1,held[13]),
        (1,held[14]),(1,held[15]),(1,held[16]),(1,held[17]),(1,held[18]),(1,held[19]),(1,held[20]),(1,held[21])],&[]) {
        Some(value)=>value,None=>return None,
    };
    let k = match frame(&[], called) { Some(value)=>value,None=>return None };
    match frame(&[(1,Some(h))], &[Some(k)]) { Some(e0)=>Some((h,k,e0)),None=>None }
}
const fn creation_static_parts() -> Option<(u64,u64,u64)> {
    combine_creation_static(&[frames::plain_api(),frames::cancellable_api(),frames::run(),frames::token(),
        frames::inputs(),frames::input_facts(),frames::borrowed(),frames::dynamic_bound(),frames::domain_bound(),
        frames::layout_peak(),frames::control_query(),frames::budget(),frames::prepare(),frames::publish(),
        frames::terminate_before(),frames::terminate_after(),frames::number_fact(),frames::input_record(),
        frames::planning_record(),frames::observed_record(),frames::error_record(),frames::report()], &called())
}
pub(super) const fn creation_preentry_control_cost() -> Option<u64> {
    match creation_static_parts() { Some((_,_,e0))=>Some(e0),None=>None }
}

/// E0覆盖下只查一次真实owning业务报价，E=HΣ+max(K,C_O)。
/// 静态来源仅inline const读取；实际报价/受检和失败保留原错与真实操作数。
/// 时间/空间O(1)，无申请、取消、共享写或新增运行期费用表。
pub(in crate::rational::owning::create) fn creation_control_cost() -> CreationResult<u64> {
    let parent = const { match creation_static_parts() { Some((h,_,_))=>h,None=>panic!("NUMERIC_CREATION_STATIC_UNSUPPORTED") } };
    let static_peak = const { match creation_static_parts() { Some((_,k,_))=>k,None=>panic!("NUMERIC_CREATION_STATIC_UNSUPPORTED") } };
    let received = rational_owning_control_cost();
    let owning = match received {
        Ok(matched)=>matched,
        Err(error)=>{
            let module=Module::Numeric; let site=Site::ResourcePlanning; let position=Position::NotApplicable; let trigger=Trigger::Unavailable;
            let failure=RationalCreationFailure {error,module,site,position,trigger}; return Err(failure);
        }
    };
    let mut peak=static_peak; let larger=owning>peak; if larger {peak=owning;}
    let checked=checked_add(parent,peak);
    let control=match checked {
        Some(matched)=>matched,
        None=>{
            let code=ErrorCode::RepresentationCapacityExceeded; let error=Error::new(code);
            let module=Module::Numeric; let site=Site::ResourcePlanning; let position=Position::NotApplicable;
            let trigger=Trigger::CheckedAddOverflow {left:parent,right:peak};
            let failure=RationalCreationFailure {error,module,site,position,trigger}; return Err(failure);
        }
    };
    Ok(control)
}

#[cfg(test)]
mod contract;
