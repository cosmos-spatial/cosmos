//! 按实际形参、具名局部、完整返回与子调用独立重建 u128 参考。
//! 已批准 base/Memory 子链只作为叶来源，不调用新的 numeric 生产报价生成期望。

use core::{cmp::Ordering, mem::size_of};
use cosmos_foundation::{CancellationToken, Error, Result, error_new_control_cost,
    cancellation_token_control_cost, checked_usize_to_u64_control_cost,
    checked_u64_binary_control_cost, checked_ceil_div_control_cost};
use cosmos_memory::{BufferLayout, buffer_layout_for_capacity_control_cost, buffer_layout_capacity_control_cost};
use crate::{NaturalRef, NaturalCapacity};

pub(crate) fn s<T>() -> u128 { size_of::<T>() as u128 }

pub(crate) fn frame(parameters: &[u128], locals: &[u128], returned: u128, fallible: bool, children: &[u128]) -> u128 {
    parameters.iter().chain(locals).copied().chain(core::iter::once(returned))
        .chain(core::iter::once(if fallible { s::<Error>() } else { 0 }))
        .try_fold(0_u128, u128::checked_add).unwrap()
        .checked_add(children.iter().copied().max().unwrap_or(0)).unwrap()
}

pub(crate) struct Reference {
    pub(crate) standard: [u128; 8],
    pub(crate) observe: u128,
    pub(crate) read: u128,
    pub(crate) construct: u128,
    pub(crate) step: u128,
    pub(crate) compare: u128,
    pub(crate) capacity: u128,
    pub(crate) accessors: [u128; 5],
    pub(crate) all: u128,
}

pub(crate) fn model() -> Reference {
    let ptr_intr = frame(&[s::<*const [u32]>()], &[], s::<usize>(), false, &[]);
    let metadata = frame(&[s::<*const [u32]>()], &[], s::<usize>(), false, &[ptr_intr]);
    let len = frame(&[s::<&[u32]>()], &[s::<*const [u32]>()], s::<usize>(), false, &[metadata]);
    let get_intr = frame(&[s::<&[u32]>(),s::<usize>()], &[], s::<&u32>(), false, &[]);
    let index = frame(&[s::<usize>(),s::<&[u32]>()], &[s::<usize>(),s::<bool>(),s::<&u32>()],
        s::<Option<&u32>>(), false, &[len,get_intr]);
    let get = frame(&[s::<&[u32]>(),s::<usize>()], &[], s::<Option<&u32>>(), false, &[index]);
    let ctlz = frame(&[s::<u32>()], &[], s::<u32>(), false, &[]);
    let leading = frame(&[s::<u32>()], &[s::<u32>()], s::<u32>(), false, &[ctlz]);
    let error = error_new_control_cost().unwrap() as u128;
    let observe = frame(&[s::<CancellationToken<'_>>()], &[s::<bool>()], s::<Result<()>>(), true,
        &[cancellation_token_control_cost().unwrap() as u128,error]);
    let read = frame(&[s::<&[u32]>(),s::<usize>()], &[s::<Option<&u32>>(),s::<u32>()],
        s::<Result<u32>>(), true, &[get,error]);
    let construct = frame(&[s::<&[u32]>(),s::<CancellationToken<'_>>()],
        &[s::<usize>(),s::<usize>(),s::<bool>(),s::<bool>(),s::<Result<()>>(),s::<Result<u32>>(),
            s::<u32>(),s::<u32>(),s::<u32>(),s::<u64>(),s::<u64>(),s::<u64>(),s::<u64>(),
            s::<Option<u64>>(),s::<Option<u64>>(),s::<Option<u64>>(),s::<NaturalRef<'_>>()],
        s::<Result<NaturalRef<'_>>>(), true, &[observe,len,read,leading,
            checked_usize_to_u64_control_cost().unwrap() as u128,
            checked_u64_binary_control_cost().unwrap() as u128,error]);
    let step = frame(&[s::<&[u32]>(),s::<&[u32]>(),s::<&mut usize>(),s::<CancellationToken<'_>>()],
        &[6*s::<usize>(),7*s::<bool>(),s::<Result<u32>>(),s::<Result<u32>>(),s::<u32>(),s::<u32>(),
            s::<Result<()>>(),s::<Ordering>(),s::<Option<Ordering>>()],
        s::<Result<Option<Ordering>>>(), true, &[observe,len,read]);
    let limbs = frame(&[s::<&NaturalRef<'_>>()], &[], s::<&[u32]>(), false, &[]);
    let bits = frame(&[s::<&NaturalRef<'_>>()], &[], s::<u64>(), false, &[]);
    let max_bits = frame(&[s::<&NaturalCapacity>()], &[], s::<u64>(), false, &[]);
    let limb_capacity = frame(&[s::<&NaturalCapacity>()], &[s::<&BufferLayout<u32>>()], s::<usize>(),
        false, &[buffer_layout_capacity_control_cost::<u32>().unwrap() as u128]);
    let allocation = frame(&[s::<&NaturalCapacity>()], &[], s::<BufferLayout<u32>>(), false, &[]);
    let compare = frame(&[s::<&NaturalRef<'_>>(),s::<&NaturalRef<'_>>(),s::<CancellationToken<'_>>()],
        &[s::<&[u32]>(),s::<&[u32]>(),s::<usize>(),s::<&mut usize>(),
            s::<Result<Option<Ordering>>>(),s::<Option<Ordering>>(),s::<Ordering>()],
        s::<Result<Ordering>>(), true, &[limbs,len,step]);
    let capacity = frame(&[s::<u64>()], &[s::<u64>(),s::<bool>(),s::<Option<u64>>(),
        s::<Result<BufferLayout<u32>>>(),s::<BufferLayout<u32>>(),s::<NaturalCapacity>()],
        s::<Result<NaturalCapacity>>(), true, &[checked_ceil_div_control_cost().unwrap() as u128,
            buffer_layout_for_capacity_control_cost::<u32>().unwrap() as u128,error]);
    let accessors = [limbs,bits,max_bits,limb_capacity,allocation];
    let all = *[construct,compare,capacity,limbs,bits,max_bits,limb_capacity,allocation].iter().max().unwrap();
    Reference { standard: [ptr_intr,metadata,len,get_intr,index,get,ctlz,leading],
        observe,read,construct,step,compare,capacity,accessors,all }
}
