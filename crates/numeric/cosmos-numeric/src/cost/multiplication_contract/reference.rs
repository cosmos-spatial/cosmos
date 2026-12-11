//! 独立按实际参数、具名局部及完整返回重建u128，不读取新生产总价。
use core::ops::RangeTo;
use cosmos_foundation::{CancellationToken,Result,error_new_control_cost,checked_u64_binary_control_cost};
use crate::{NaturalRef,NaturalCapacity};
use crate::cost::{contract::reference::{s,frame,model as old_model},addition_contract::reference::model as add_model};

pub(crate) struct Reference {pub(crate) parents:[u128;7],pub(crate) all:u128}
pub(crate) fn model()->Reference {
    let old=old_model(); let addition=add_model(); let error=error_new_control_cost().unwrap() as u128;
    let bits=frame(&[2*s::<&NaturalRef<'_>>()],
        &[2*s::<&[u32]>(),2*s::<usize>(),3*s::<bool>(),3*s::<u64>(),s::<Option<u64>>()],
        s::<Result<u64>>(),true,&[old.accessors[0],old.standard[2],old.accessors[1],checked_u64_binary_control_cost().unwrap() as u128,error]);
    let plan=frame(&[2*s::<&NaturalRef<'_>>()],
        &[s::<Result<u64>>(),s::<u64>(),s::<Result<NaturalCapacity>>(),s::<NaturalCapacity>()],
        s::<Result<NaturalCapacity>>(),true,&[bits,old.capacity]);
    let preflight=frame(&[2*s::<&NaturalRef<'_>>(),s::<&[u32]>(),s::<&NaturalCapacity>()],
        &[s::<Result<u64>>(),2*s::<u64>(),8*s::<usize>(),8*s::<bool>(),2*s::<&[u32]>(),s::<(u64,usize,usize)>()],
        s::<Result<(u64,usize,usize)>>(),true,&[bits,old.accessors[2],old.accessors[3],old.standard[2],old.accessors[0],error]);
    let clear=frame(&[s::<&mut[u32]>(),s::<usize>(),s::<&mut usize>(),s::<CancellationToken<'_>>()],
        &[s::<&mut[u32]>(),7*s::<usize>(),5*s::<bool>(),2*s::<Result<()>>()],
        s::<Result<bool>>(),true,&[old.observe,old.standard[2],addition.parents[3],error]);
    let step=frame(&[2*s::<&[u32]>(),s::<&mut[u32]>(),s::<usize>(),2*s::<&mut usize>(),s::<&mut u64>(),s::<CancellationToken<'_>>()],
        &[s::<&[u32]>(),2*s::<&mut[u32]>(),18*s::<usize>(),10*s::<u64>(),5*s::<u32>(),22*s::<bool>(),3*s::<Result<()>>(),3*s::<Result<u32>>()],
        s::<Result<bool>>(),true,&[old.observe,old.standard[2],old.read,addition.parents[3],error]);
    let finish=frame(&[s::<&mut[u32]>(),2*s::<usize>(),s::<u64>(),s::<CancellationToken<'_>>()],
        &[3*s::<usize>(),s::<u64>(),8*s::<bool>(),2*s::<&[u32]>(),s::<Result<u32>>(),s::<u32>(),s::<RangeTo<usize>>(),s::<Option<&[u32]>>(),s::<Result<NaturalRef<'_>>>(),s::<NaturalRef<'_>>(),s::<&NaturalRef<'_>>()],
        s::<Result<NaturalRef<'_>>>(),true,&[old.standard[2],old.read,addition.standard[10],old.construct,old.accessors[1],error]);
    let product=frame(&[2*s::<&NaturalRef<'_>>(),s::<&mut[u32]>(),s::<&NaturalCapacity>(),s::<CancellationToken<'_>>()],
        &[3*s::<&mut[u32]>(),s::<Result<()>>(),3*s::<&[u32]>(),s::<Result<(u64,usize,usize)>>(),s::<(u64,usize,usize)>(),6*s::<usize>(),2*s::<u64>(),3*s::<&mut usize>(),s::<&mut u64>(),2*s::<Result<bool>>(),8*s::<bool>(),s::<Result<NaturalRef<'_>>>(),s::<NaturalRef<'_>>()],
        s::<Result<NaturalRef<'_>>>(),true,&[old.observe,preflight,old.accessors[0],old.standard[2],clear,step,finish,error]);
    Reference {parents:[bits,plan,preflight,clear,step,finish,product],all:old.all.max(plan).max(product)}
}
