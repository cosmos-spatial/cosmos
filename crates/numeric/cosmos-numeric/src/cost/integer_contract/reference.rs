//! 独立按四父参数、局部、完整返回及旧参考来源重建u128，不读取新生产报价。

use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken, Result, error_new_control_cost};
use crate::{IntegerRef, IntegerSign, NaturalRef};
use super::super::contract::reference::{s, frame, model as numeric_model};

pub(super) struct Reference {
    pub(super) held: [u128;4],
    pub(super) parents: [u128;4],
    pub(super) sources: [u128;6],
    pub(super) all: u128,
}

pub(super) fn model() -> Reference {
    let old = numeric_model();
    let sign = frame(&[s::<&IntegerRef<'_>>()],&[],s::<IntegerSign>(),false,&[]);
    let magnitude = frame(&[s::<&IntegerRef<'_>>()],&[],s::<&NaturalRef<'_>>(),false,&[]);
    let construct = frame(&[s::<IntegerSign>(),s::<NaturalRef<'_>>(),s::<CancellationToken<'_>>()],
        &[s::<Result<()>>(),s::<&NaturalRef<'_>>(),s::<&[u32]>(),s::<usize>(),
            s::<bool>(),s::<bool>(),s::<bool>(),s::<IntegerRef<'_>>()],
        s::<Result<IntegerRef<'_>>>(),true,&[]);
    let compare = frame(&[s::<&IntegerRef<'_>>(),s::<&IntegerRef<'_>>(),s::<CancellationToken<'_>>()],
        &[s::<Result<()>>(),s::<IntegerSign>(),s::<IntegerSign>(),s::<(IntegerSign,IntegerSign)>(),
            s::<&NaturalRef<'_>>(),s::<&NaturalRef<'_>>(),s::<Result<Ordering>>(),
            s::<Ordering>(),s::<bool>(),s::<Ordering>()],s::<Result<Ordering>>(),true,&[]);
    let sources = [old.all,error_new_control_cost().unwrap() as u128,old.observe,
        old.accessors[0],old.standard[2],old.compare];
    let q_construct = construct.checked_add(*[sources[2],sources[3],sources[4],sources[1]].iter().max().unwrap()).unwrap();
    let q_compare = compare.checked_add(*[sources[2],sign,magnitude,sources[5]].iter().max().unwrap()).unwrap();
    let parents = [sign,magnitude,q_construct,q_compare];
    let all = *[sources[0],sign,magnitude,q_construct,q_compare].iter().max().unwrap();
    Reference { held:[sign,magnitude,construct,compare],parents,sources,all }
}
