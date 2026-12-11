//! 按六父参数、局部及完整返回独立重建；旧标准链只引用已批参考。

use core::ops::RangeTo;
use cosmos_foundation::{CancellationToken,Result,error_new_control_cost,checked_u64_binary_control_cost,checked_u64_to_usize_control_cost};
use crate::{NaturalRef,NaturalCapacity};
use crate::cost::{contract::reference::{s,frame,model as old_model},addition_contract::reference::model as add_model};

pub(crate) struct Reference { pub(crate) parents:[u128;6],pub(crate) all:u128 }

pub(crate) fn model()->Reference {
    let old=old_model();let addition=add_model();let error=error_new_control_cost().unwrap() as u128;
    let bits=frame(&[s::<&NaturalRef<'_>>(),s::<u64>()],
        &[2*s::<u64>(),s::<&[u32]>(),s::<usize>(),s::<bool>(),s::<Option<u64>>()],s::<Result<u64>>(),true,
        &[old.accessors[0],old.standard[2],old.accessors[1],checked_u64_binary_control_cost().unwrap() as u128,error]);
    let plan=frame(&[s::<&NaturalRef<'_>>(),s::<u64>()],
        &[s::<Result<u64>>(),s::<u64>(),s::<Result<NaturalCapacity>>(),s::<NaturalCapacity>()],s::<Result<NaturalCapacity>>(),true,&[bits,old.capacity]);
    let preflight=frame(&[s::<&NaturalRef<'_>>(),s::<u64>(),s::<&[u32]>(),s::<&NaturalCapacity>()],
        &[s::<Result<u64>>(),2*s::<u64>(),2*s::<usize>(),2*s::<bool>()],s::<Result<u64>>(),true,
        &[bits,old.accessors[2],old.accessors[3],old.standard[2],error]);
    let step=frame(&[s::<&[u32]>(),s::<&mut [u32]>(),2*s::<usize>(),s::<u32>(),2*s::<&mut usize>(),s::<&mut u64>(),s::<CancellationToken<'_>>()],
        &[2*s::<Result<()>>(),10*s::<usize>(),2*s::<u32>(),15*s::<bool>(),s::<Result<u32>>(),7*s::<u64>(),s::<&mut [u32]>()],
        s::<Result<bool>>(),true,&[old.observe,old.standard[2],old.read,addition.parents[3],error]);
    let finish=frame(&[s::<&mut [u32]>(),2*s::<usize>(),s::<u32>(),2*s::<u64>(),s::<CancellationToken<'_>>()],
        &[s::<&mut [u32]>(),s::<usize>(),s::<u32>(),2*s::<u64>(),5*s::<bool>(),s::<Result<()>>(),
            2*s::<&[u32]>(),s::<RangeTo<usize>>(),s::<Option<&[u32]>>(),s::<Result<NaturalRef<'_>>>(),s::<NaturalRef<'_>>(),s::<&NaturalRef<'_>>()],
        s::<Result<NaturalRef<'_>>>(),true,&[addition.parents[3],addition.standard[10],old.construct,old.accessors[1],error]);
    let shifted=frame(&[s::<&NaturalRef<'_>>(),s::<u64>(),s::<&mut [u32]>(),s::<&NaturalCapacity>(),s::<CancellationToken<'_>>()],
        &[4*s::<u64>(),2*s::<&mut [u32]>(),s::<Result<()>>(),2*s::<&[u32]>(),s::<Result<u64>>(),7*s::<usize>(),s::<u32>(),5*s::<bool>(),
            s::<Option<usize>>(),2*s::<&mut usize>(),s::<&mut u64>(),s::<Result<bool>>(),s::<Result<NaturalRef<'_>>>(),s::<NaturalRef<'_>>()],
        s::<Result<NaturalRef<'_>>>(),true,&[old.observe,preflight,old.accessors[0],old.standard[2],checked_u64_to_usize_control_cost().unwrap() as u128,step,finish,error]);
    Reference {parents:[bits,plan,preflight,step,finish,shifted],all:old.all.max(plan).max(shifted)}
}
