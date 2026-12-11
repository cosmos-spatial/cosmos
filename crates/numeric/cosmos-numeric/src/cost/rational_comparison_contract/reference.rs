//! 独立 u128 按实际参数、局部和完整返回重建四父；下层完整家族只作叶来源。
use super::super::contract::reference::{frame, model as old_model, s};
use crate::{IntegerRef, IntegerSign, NaturalCapacity, NaturalRef, RationalRef};
use cosmos_foundation::{CancellationToken, Result};
use core::cmp::Ordering;
type CC = (NaturalCapacity, NaturalCapacity);
pub(crate) struct Reference {
    pub(crate) held: [u128;4],
    pub(crate) parents: [u128;4],
    pub(crate) sources: [u128;5],
    pub(crate) all: u128,
}
pub(crate) fn model() -> Reference {
    let old = old_model();
    let sources = [old.all,crate::integer_representation_control_cost().unwrap() as u128,
        crate::rational_normalization_control_cost().unwrap() as u128,
        crate::natural_multiplication_control_cost().unwrap() as u128,old.observe];
    let plan = |c: &[u128]| frame(&[2*s::<&RationalRef<'_, '_>>()],
        &[2*s::<&IntegerRef<'_>>(),4*s::<&NaturalRef<'_>>(),2*s::<Result<NaturalCapacity>>(),
            2*s::<NaturalCapacity>(),s::<CC>()],s::<Result<CC>>(),true,c);
    let check = |c: &[u128]| frame(&[2*s::<&RationalRef<'_, '_>>(),2*s::<&[u32]>(),2*s::<&NaturalCapacity>()],
        &[2*s::<&IntegerRef<'_>>(),4*s::<&NaturalRef<'_>>(),2*s::<Result<(u64,usize,usize)>>()],s::<Result<()>>(),true,c);
    let products = |c: &[u128]| frame(&[4*s::<&NaturalRef<'_>>(),2*s::<&mut[u32]>(),2*s::<&NaturalCapacity>(),s::<CancellationToken<'_>>()],
        &[2*s::<&mut[u32]>(),2*s::<Result<NaturalRef<'_>>>(),2*s::<NaturalRef<'_>>(),2*s::<&NaturalRef<'_>>(),s::<Result<Ordering>>()],s::<Result<Ordering>>(),true,c);
    let compare = |c: &[u128]| frame(&[2*s::<&RationalRef<'_, '_>>(),2*s::<&mut[u32]>(),2*s::<&NaturalCapacity>(),s::<CancellationToken<'_>>()],
        &[2*s::<Result<()>>(),2*s::<&[u32]>(),2*s::<&IntegerRef<'_>>(),2*s::<IntegerSign>(),
            s::<(IntegerSign,IntegerSign)>(),4*s::<&NaturalRef<'_>>(),2*s::<&mut[u32]>(),
            s::<Result<Ordering>>(),s::<Ordering>(),s::<bool>(),s::<Ordering>()],s::<Result<Ordering>>(),true,c);
    let qp=plan(&[sources[2],sources[1],sources[3]]);
    let qc=check(&[sources[2],sources[1],sources[3]]);
    let qm=products(&[sources[3],sources[0]]);
    let qr=compare(&[sources[4],qc,sources[2],sources[1],qm]);
    let all=sources.into_iter().chain([qp,qc,qm,qr]).max().unwrap();
    Reference {held:[plan(&[]),check(&[]),products(&[]),compare(&[])],parents:[qp,qc,qm,qr],sources,all}
}
