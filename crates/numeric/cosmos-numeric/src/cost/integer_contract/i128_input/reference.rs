//! 按参数、局部和完整返回逐项重建 u128；旧支持来自既有独立参考。

use core::ops::RangeTo;
use cosmos_foundation::{CancellationToken, ErrorStage, Result, error_new_control_cost};
use crate::{IntegerRef, IntegerSign, NaturalRef};
use crate::cost::contract::reference::{s, frame, model as natural_model};
use crate::cost::addition_contract::reference::model as addition_model;
use super::super::reference::model as integer_model;

pub(super) struct Reference {
    pub(super) held: [u128;4],
    pub(super) parents: [u128;4],
    pub(super) sources: [u128;8],
    pub(super) all: u128,
}

pub(super) fn model() -> Reference {
    let natural = natural_model();
    let integer = integer_model();
    let addition = addition_model();
    let denominator = frame(&[s::<i128>(), s::<CancellationToken<'_>>()],
        &[s::<Result<()>>(), s::<bool>(), s::<ErrorStage>(), s::<Option<ErrorStage>>()],
        s::<Result<()>>(), true, &[]);
    let write = frame(&[s::<u128>(), s::<&mut [u32;4]>()],
        &[s::<&mut [u32;4]>(), s::<&mut [u32]>(), s::<u128>(), s::<usize>(), s::<usize>(),
            s::<usize>(), s::<bool>(), s::<bool>(), s::<u128>(), s::<u128>(), s::<u32>(),
            s::<&mut [u32]>(), s::<Result<()>>()], s::<Result<usize>>(), true, &[]);
    let prefix = frame(&[s::<&[u32;4]>(), s::<usize>()],
        &[s::<&[u32]>(), s::<RangeTo<usize>>(), s::<Option<&[u32]>>(), s::<&[u32]>()],
        s::<Result<&[u32]>>(), true, &[]);
    let bind = frame(&[s::<i128>(), s::<&mut [u32;4]>(), s::<CancellationToken<'_>>()],
        &[s::<Result<()>>(), s::<bool>(), s::<bool>(), s::<IntegerSign>(), s::<i128>(), s::<i128>(),
            s::<u128>(), s::<u128>(), s::<&mut [u32;4]>(), s::<Result<usize>>(), s::<usize>(),
            s::<&[u32;4]>(), s::<Result<&[u32]>>(), s::<&[u32]>(), s::<Result<NaturalRef<'_>>>(),
            s::<NaturalRef<'_>>(), s::<Result<IntegerRef<'_>>>()], s::<Result<IntegerRef<'_>>>(), true, &[]);
    let sources = [natural.all, integer.all, error_new_control_cost().unwrap() as u128, natural.observe,
        addition.parents[3], addition.standard[10], natural.construct, integer.parents[2]];
    let q_denominator = denominator.checked_add(sources[3].max(sources[2])).unwrap();
    let q_write = write.checked_add(sources[4]).unwrap();
    let q_prefix = prefix.checked_add(sources[5].max(sources[2])).unwrap();
    let q_bind = bind.checked_add(*[sources[3], q_write, q_prefix, sources[6], sources[7]].iter().max().unwrap()).unwrap();
    let all = *[sources[0], sources[1], q_denominator, q_write, q_prefix, q_bind].iter().max().unwrap();
    Reference { held:[denominator,write,prefix,bind], parents:[q_denominator,q_write,q_prefix,q_bind], sources, all }
}
