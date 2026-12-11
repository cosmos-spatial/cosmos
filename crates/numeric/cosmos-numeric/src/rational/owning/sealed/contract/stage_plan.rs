//! 局部固定retained=used输入的真实B及pack/control阶段预算。
use cosmos_foundation::{CancellationState,Result,checked::{checked_add,checked_sub,checked_mul,checked_usize_to_u64}};
use cosmos_memory::SharedControlLayout;
use crate::RationalRef;
use super::{plan::HP,cost::creation_control_cost,super::super::pack::packed_layout};
/// 只允许已在可变借出前记录retained=used的两类固定来源；不覆盖任意owner。
pub(super) fn stage_borrowed(source:&RationalRef<'_,'_>)->Result<u64> {
    let integer=source.numerator();let n=integer.magnitude();let d=source.denominator();let ns=n.limbs();let ds=d.limbs();
    let nl=ns.len();let dl=ds.len();let w=core::mem::size_of::<u32>();let f=core::mem::size_of::<RationalRef<'_,'_>>();let state=core::mem::size_of::<CancellationState>();
    let n=checked!(checked_usize_to_u64(nl));let d=checked!(checked_usize_to_u64(dl));let w=checked!(checked_usize_to_u64(w));let f=checked!(checked_usize_to_u64(f));let state=checked!(checked_usize_to_u64(state));
    let count=checked!(checked_add(n,d));let bytes=checked!(checked_mul(count,w));let bytes=checked!(checked_add(bytes,f));let b=checked!(checked_add(bytes,state));Ok(b)
}
pub(super) fn stage_plan(source:&RationalRef<'_,'_>,include_control:bool,shortfall:u64)->Result<HP> {
    let borrowed=take!(stage_borrowed(source));let planned=take!(packed_layout(source));let (layout,_n,_d)=planned;let layout_ref=&layout;let payload=layout_ref.allocation_bytes();
    let control=take!(SharedControlLayout::<u32>::for_type());let control_ref=&control;let control=control_ref.allocation_bytes();
    let combined=checked!(checked_add(payload,control));let dynamic=if include_control {combined}else{payload};
    let exit=take!(creation_control_cost());let initial=checked!(checked_add(borrowed,exit));let limit=checked!(checked_add(initial,dynamic));let reserved=checked!(checked_sub(limit,shortfall));
    let plan=(borrowed,exit,reserved,limit);Ok(plan)
}
