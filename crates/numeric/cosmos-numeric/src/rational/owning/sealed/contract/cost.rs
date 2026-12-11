//! 三具名调用的完整费用查询与共同token/request来源；数值来源不抵扣本父槽。
use crate::cost::arithmetic::{frame,size};
use cosmos_foundation::{Error,ErrorCode,Result};
use super::{cost_types::*,creation_cost,read_cost,integration_cost};
pub(super) const fn ar<Y>()->Option<u64> {frame(&[(1,size::<R<Y>>()),(2,size::<Y>()),(1,size::<E>())],&[])}
pub(super) const fn ao<Y>()->Option<u64> {frame(&[(1,size::<Option<Y>>()),(2,size::<Y>()),(1,size::<E>())],&[])}
pub(super) const fn af<Y,Z>()->Option<u64> {frame(&[(1,size::<FR<Y,Z>>()),(2,size::<Y>()),(1,size::<(E,Z)>()),(1,size::<E>()),(1,size::<Z>())],&[])}
pub(super) const fn host_query_held()->Option<u64> {frame(&[(2,ao::<D>()),(1,ar::<D>()),(1,size::<D>()),(1,size::<B>()),(1,ao::<D>()),(1,size::<R<D>>())],&[])}
pub(super) const fn make_token()->Option<u64> {frame(&[(1,size::<Cs>()),(1,size::<Option<Cs>>()),(1,size::<T>())],&[])}
/// 本机Sized Storage的指针尺寸来源；标准内部费用采用B1明确接口TCB边界。
pub(super) const fn request_chain()->[Option<u64>;6] {
    use core::sync::atomic::{AtomicBool,Ordering};
    let get=frame(&[(2,size::<*mut u8>())],&[]);let cast=get;
    let intr=frame(&[(1,size::<*mut u8>()),(1,size::<u8>()),(1,size::<()>())],&[]);
    let atomic=frame(&[(1,size::<*mut u8>()),(1,size::<u8>()),(1,size::<Ordering>()),(1,size::<()>())],&[intr]);
    let store=frame(&[(1,size::<&AtomicBool>()),(1,size::<B>()),(1,size::<Ordering>()),(3,size::<*mut u8>()),(1,size::<u8>()),(1,size::<()>())],&[get,cast,atomic]);
    let request=frame(&[(1,size::<Cs>()),(1,size::<&AtomicBool>()),(1,size::<B>()),(1,size::<Ordering>()),(1,size::<()>())],&[store]);
    [get,cast,intr,atomic,store,request]
}
pub(super) const fn common_sources()->[Option<u64>;5] {[
    crate::natural_representation_control_cost(),crate::integer_representation_control_cost(),crate::rational_normalization_control_cost(),make_token(),request_chain()[5]
]}
pub(super) const fn creation_sources()->[Option<u64>;7] {
    let c=common_sources();[c[0],c[1],c[2],cosmos_memory::shared_control_layout_control_cost::<u32>(),
        cosmos_memory::buffer_layout_allocation_bytes_control_cost::<u32>(),c[3],c[4]]
}
pub(super) const fn integration_sources()->[Option<u64>;7] {
    let c=common_sources();[c[0],c[1],c[2],crate::rational_comparison_control_cost(),crate::rational_square_control_cost(),
        cosmos_memory::buffer_layout_allocation_bytes_control_cost::<u32>(),c[3]]
}
macro_rules! query {
    ($name:ident,$held:path,$sources:path) => {
        /// 完整静态父和全来源先成功，再真实调用生产C_O；本查询H已包含于父总和。
        /// O(1)时间/空间，无申请；未知与加法溢出拒绝，不代机器栈。
        pub(super) fn $name()->Result<u64> {
            let r=const {$held()};let parent=match r {Some(m)=>m,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
            let r=const {frame(&[],&$sources())};let support=match r {Some(m)=>m,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};
            let r=crate::rational_owning_control_cost();let owning=match r {Ok(m)=>m,Err(e)=>return Err(e)};
            let larger=owning>support;let peak=if larger {owning}else{support};
            let r=parent.checked_add(peak);let result=match r {Some(m)=>m,None=>return Err(Error::new(ErrorCode::RepresentationCapacityExceeded))};Ok(result)
        }
    };
}
query!(creation_control_cost,creation_cost::all_held,creation_sources);
query!(read_control_cost,read_cost::all_held,common_sources);
query!(integration_control_cost,integration_cost::all_held,integration_sources);
pub(super) const fn sum(h:&[Option<u64>])->Option<u64> {
    let mut total=0_u64;let mut i=0;while i<h.len(){let value=match h[i]{Some(v)=>v,None=>return None};total=match total.checked_add(value){Some(v)=>v,None=>return None};i+=1;}Some(total)
}
