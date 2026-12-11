//! 独立分开参数、具名局部和完整返回重建u128；不消费新H/Q生成expected。
use core::ops::RangeTo;
use cosmos_foundation::{CancellationToken,Result,error_new_control_cost,checked_u64_binary_control_cost};
use crate::{NaturalRef,NaturalCapacity};
use crate::cost::{contract::reference::{s,frame,model as old_model},addition_contract::reference::model as add_model,division_contract::reference::model as div_model};
pub(crate) struct Reference {pub(crate) parents:[u128;12],pub(crate) all:u128}
pub(crate) fn model()->Reference {
    let old=old_model(); let add=add_model(); let division=div_model(); let error=error_new_control_cost().unwrap() as u128;
    let bits=frame(&[2*s::<&NaturalRef<'_>>()],&[4*s::<u64>(),s::<bool>(),s::<Option<u64>>(),s::<(u64,u64)>()],s::<Result<(u64,u64)>>(),true,&[old.accessors[1],checked_u64_binary_control_cost().unwrap() as u128,error]);
    let plan=frame(&[2*s::<&NaturalRef<'_>>()],&[s::<Result<(u64,u64)>>(),s::<(u64,u64)>(),2*s::<u64>(),2*s::<Result<NaturalCapacity>>(),2*s::<NaturalCapacity>(),s::<(NaturalCapacity,NaturalCapacity)>()],s::<Result<(NaturalCapacity,NaturalCapacity)>>(),true,&[bits,old.capacity]);
    let check=frame(&[2*s::<&NaturalRef<'_>>(),4*s::<&[u32]>(),2*s::<&NaturalCapacity>()],&[4*s::<u64>(),6*s::<usize>(),6*s::<bool>(),2*s::<(u64,u64)>(),s::<Result<(u64,u64)>>()],s::<Result<(u64,u64)>>(),true,&[bits,old.accessors[2],old.accessors[3],old.standard[2],error]);
    let copy_step=frame(&[s::<&[u32]>(),s::<&mut[u32]>(),s::<&mut usize>(),s::<CancellationToken<'_>>()],&[s::<Result<()>>(),8*s::<usize>(),5*s::<bool>(),s::<Result<u32>>(),s::<u32>(),s::<&mut[u32]>(),s::<Result<()>>()],s::<Result<bool>>(),true,&[old.observe,old.standard[2],old.read,add.parents[3],error]);
    let copy=frame(&[s::<&[u32]>(),s::<&mut[u32]>(),s::<CancellationToken<'_>>()],&[2*s::<usize>(),s::<&mut[u32]>(),s::<&mut usize>(),s::<Result<bool>>(),s::<bool>()],s::<Result<usize>>(),true,&[old.standard[2],copy_step]);
    let prefix=frame(&[s::<&[u32]>(),s::<usize>(),s::<u64>(),s::<CancellationToken<'_>>()],&[s::<RangeTo<usize>>(),s::<Option<&[u32]>>(),s::<&[u32]>(),s::<Result<NaturalRef<'_>>>(),s::<NaturalRef<'_>>(),s::<&NaturalRef<'_>>(),s::<u64>(),s::<bool>()],s::<Result<NaturalRef<'_>>>(),true,&[add.standard[10],old.construct,old.accessors[1],error]);
    let remainder=frame(&[2*s::<&NaturalRef<'_>>(),s::<&mut[u32]>(),s::<&NaturalCapacity>(),s::<CancellationToken<'_>>()],&[s::<Result<()>>(),s::<Result<(u64,u64)>>(),s::<(u64,u64)>(),2*s::<u64>(),6*s::<usize>(),4*s::<bool>(),s::<&[u32]>(),s::<Result<usize>>(),2*s::<&mut[u32]>(),s::<Option<&mut[u32]>>(),s::<Result<(usize,usize)>>(),s::<(usize,usize)>(),s::<Result<NaturalRef<'_>>>()],s::<Result<usize>>(),true,&[old.observe,division.all,old.accessors[2],old.accessors[3],old.standard[2],old.accessors[0],error]);
    let pack = frame(
        &[s::<&[u32]>(), s::<usize>()],
        &[s::<RangeTo<usize>>(), s::<Option<&[u32]>>(), s::<Result<&[u32]>>(), s::<&[u32]>(),
          s::<u128>(), s::<core::slice::Iter<'_, u32>>(), s::<core::iter::Rev<core::slice::Iter<'_, u32>>>(),
          s::<Option<&u32>>(), s::<&u32>()],
        s::<Result<u128>>(), true, &[add.standard[10], error],
    );
    let finish_short = frame(
        &[s::<u128>(), s::<&mut [u32]>(), s::<CancellationToken<'_>>()],
        &[2*s::<Result<()>>(), 3*s::<u32>(), 3*s::<usize>(), s::<bool>(), s::<&mut [u32]>(),
          s::<u128>(), 2*s::<core::ops::Range<usize>>(), s::<Option<usize>>()],
        s::<Result<usize>>(), true, &[old.standard[2], add.parents[3], error, old.observe],
    );
    let short = frame(
        &[s::<&mut [u32]>(), s::<&[u32]>(), 2*s::<usize>(), s::<CancellationToken<'_>>()],
        &[s::<&[u32]>(), 2*s::<Result<u128>>(), 3*s::<u128>(), 2*s::<Result<()>>(),
          3*s::<u64>(), s::<&mut [u32]>()],
        s::<Result<usize>>(), true, &[pack, old.observe, finish_short],
    );
    // 两个构造中间结果在通用轮，最后的 gcd_prefix 直接使用函数返回槽。
    let work=frame(&[3*s::<&mut[u32]>(),2*s::<usize>(),s::<u64>(),s::<&NaturalCapacity>(),s::<CancellationToken<'_>>()],&[s::<Result<()>>(),3*s::<bool>(),4*s::<&[u32]>(),2*s::<Result<NaturalRef<'_>>>(),2*s::<NaturalRef<'_>>(),2*s::<&NaturalRef<'_>>(),3*s::<&mut[u32]>(),3*s::<Result<usize>>(),s::<usize>()],s::<Result<NaturalRef<'_>>>(),true,&[old.observe,prefix,remainder,short]);
    let public=frame(&[2*s::<&NaturalRef<'_>>(),4*s::<&mut[u32]>(),2*s::<&NaturalCapacity>(),s::<CancellationToken<'_>>()],&[s::<Result<()>>(),8*s::<&[u32]>(),s::<Result<(u64,u64)>>(),s::<(u64,u64)>(),2*s::<u64>(),6*s::<&mut[u32]>(),3*s::<Result<usize>>(),3*s::<usize>(),2*s::<Result<NaturalRef<'_>>>(),s::<NaturalRef<'_>>(),s::<&NaturalRef<'_>>()],s::<Result<NaturalRef<'_>>>(),true,&[old.observe,check,old.accessors[0],copy,work,prefix]);
    Reference {parents:[bits,plan,check,copy_step,copy,prefix,remainder,pack,finish_short,short,work,public],all:old.all.max(division.all).max(plan).max(public)}
}
