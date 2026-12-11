//! 独立按参数、局部、完整返回重建u128；不读取本包生产H/Q或总价。
use core::{cmp::Ordering,ops::RangeTo};
use core::num::NonZeroU32;
use cosmos_foundation::{CancellationToken,Result,error_new_control_cost,checked_u64_binary_control_cost,checked_ceil_div_control_cost,checked_u64_to_usize_control_cost};
use crate::{NaturalRef,NaturalCapacity};
use crate::cost::{contract::reference::{s,frame,model as old_model},addition_contract::reference::model as add_model};
pub(crate) struct Reference {pub(crate) parents:[u128;14],pub(crate) all:u128}
pub(crate) fn model()->Reference {
    let old=old_model(); let add=add_model(); let error=error_new_control_cost().unwrap() as u128;
    let bits=frame(&[2*s::<&NaturalRef<'_>>()],&[2*s::<&[u32]>(),2*s::<usize>(),2*s::<bool>(),3*s::<u64>(),s::<Option<u64>>(),s::<(u64,u64)>()],s::<Result<(u64,u64)>>(),true,&[old.accessors[0],old.standard[2],old.accessors[1],checked_u64_binary_control_cost().unwrap() as u128,error]);
    let plan=frame(&[2*s::<&NaturalRef<'_>>()],&[s::<Result<(u64,u64)>>(),s::<(u64,u64)>(),2*s::<u64>(),2*s::<Result<NaturalCapacity>>(),2*s::<NaturalCapacity>(),s::<(NaturalCapacity,NaturalCapacity)>()],s::<Result<(NaturalCapacity,NaturalCapacity)>>(),true,&[bits,old.capacity]);
    let words=frame(&[s::<u64>()],&[s::<Option<u64>>(),s::<u64>(),s::<Option<usize>>(),s::<usize>()],s::<Result<usize>>(),true,&[checked_ceil_div_control_cost().unwrap() as u128,checked_u64_to_usize_control_cost().unwrap() as u128,error]);
    let preflight=frame(&[2*s::<&NaturalRef<'_>>(),2*s::<&[u32]>(),2*s::<&NaturalCapacity>()],&[s::<Result<(u64,u64)>>(),s::<(u64,u64)>(),4*s::<u64>(),6*s::<usize>(),5*s::<bool>(),s::<&[u32]>(),s::<Result<usize>>(),s::<(u64,u64,usize,usize)>()],s::<Result<(u64,u64,usize,usize)>>(),true,&[bits,old.accessors[2],old.accessors[3],old.standard[2],old.accessors[0],words,error]);
    let clear_step=frame(&[s::<&mut[u32]>(),s::<usize>(),s::<&mut usize>(),s::<CancellationToken<'_>>()],&[s::<&mut[u32]>(),7*s::<usize>(),5*s::<bool>(),2*s::<Result<()>>()],s::<Result<bool>>(),true,&[old.observe,old.standard[2],add.parents[3],error]);
    let clear=frame(&[s::<&mut[u32]>(),s::<usize>(),s::<CancellationToken<'_>>()],&[s::<usize>(),s::<&mut[u32]>(),s::<&mut usize>(),s::<Result<bool>>(),s::<bool>()],s::<Result<()>>(),true,&[clear_step]);
    let shift=frame(&[s::<&mut[u32]>(),s::<usize>(),2*s::<&mut usize>(),s::<&mut u64>(),s::<CancellationToken<'_>>()],&[s::<Result<()>>(),7*s::<usize>(),8*s::<bool>(),7*s::<u64>(),s::<&[u32]>(),s::<Result<u32>>(),2*s::<u32>(),s::<&mut[u32]>(),s::<Result<()>>()],s::<Result<bool>>(),true,&[old.observe,old.standard[2],old.read,add.parents[3],error]);
    let compare=frame(&[2*s::<&[u32]>(),s::<usize>(),s::<CancellationToken<'_>>()],&[s::<RangeTo<usize>>(),s::<Option<&[u32]>>(),s::<&[u32]>(),s::<usize>(),s::<&mut usize>(),s::<Result<Option<Ordering>>>(),s::<Option<Ordering>>(),s::<Ordering>()],s::<Result<Ordering>>(),true,&[add.standard[10],old.step,error]);
    let sub=frame(&[s::<&[u32]>(),s::<&mut[u32]>(),s::<usize>(),2*s::<&mut usize>(),s::<&mut u64>(),s::<CancellationToken<'_>>()],&[8*s::<usize>(),8*s::<u64>(),3*s::<u32>(),11*s::<bool>(),2*s::<Result<()>>(),2*s::<Result<u32>>(),s::<&[u32]>(),s::<&mut[u32]>()],s::<Result<bool>>(),true,&[old.observe,old.standard[2],old.read,add.parents[3],error]);
    let advance=frame(&[s::<&[u32]>(),s::<&mut[u32]>(),s::<usize>(),s::<u64>(),s::<&mut usize>(),s::<CancellationToken<'_>>()],&[s::<Result<()>>(),6*s::<bool>(),2*s::<usize>(),2*s::<u64>(),2*s::<&mut[u32]>(),4*s::<&mut usize>(),2*s::<&mut u64>(),2*s::<Result<bool>>(),s::<&[u32]>(),s::<Result<Ordering>>(),s::<Ordering>()],s::<Result<bool>>(),true,&[old.observe,shift,compare,sub,error]);
    let qbit=frame(&[s::<&mut[u32]>(),s::<usize>(),s::<u32>(),s::<bool>(),s::<&mut usize>()],&[2*s::<usize>(),4*s::<bool>(),s::<&[u32]>(),s::<Result<u32>>(),3*s::<u32>(),s::<&mut[u32]>(),s::<Result<()>>()],s::<Result<()>>(),true,&[old.standard[2],old.read,add.parents[3],error]);
    let word = frame(
        &[s::<&[u32]>(), s::<NonZeroU32>(), s::<Option<&mut [u32]>>(),
            s::<&mut [u32]>(), s::<usize>(), s::<CancellationToken<'_>>()],
        &[2 * s::<usize>(), 3 * s::<u64>(), 2 * s::<u32>(), 3 * s::<bool>(),
            s::<&&mut [u32]>(), s::<&mut &mut [u32]>(), s::<Result<u32>>(),
            s::<Result<()>>(), s::<(usize, usize)>()],
        s::<Result<(usize, usize)>>(), true,
        &[old.standard[2], clear, old.observe, old.read, add.parents[3], error],
    );
    let prefix = frame(
        &[s::<&[u32]>(), 2 * s::<u64>(), s::<&mut [u32]>(), s::<usize>(), s::<CancellationToken<'_>>()],
        &[7 * s::<usize>(), 2 * s::<Option<usize>>(), 3 * s::<u32>(), 7 * s::<bool>(),
            2 * s::<Result<u32>>(), 2 * s::<Result<()>>()],
        s::<Result<usize>>(), true,
        &[checked_u64_to_usize_control_cost().unwrap() as u128, old.standard[2],
            old.observe, old.read, add.parents[3], error],
    );
    let work=frame(&[2*s::<&NaturalRef<'_>>(),s::<Option<&mut[u32]>>(),s::<&mut[u32]>(),s::<usize>(),s::<CancellationToken<'_>>()],&[3*s::<&[u32]>(),7*s::<usize>(),8*s::<u64>(),4*s::<u32>(),10*s::<bool>(),2*s::<&mut Option<&mut[u32]>>(),2*s::<&mut &mut[u32]>(),4*s::<&mut[u32]>(),2*s::<&mut usize>(),s::<Option<usize>>(),s::<Result<u32>>(),s::<Result<bool>>(),7*s::<Result<()>>(),s::<Result<usize>>(),s::<(usize,usize)>(),s::<&u32>(),s::<Option<NonZeroU32>>(),s::<Result<NonZeroU32>>(),s::<NonZeroU32>()],s::<Result<(usize,usize)>>(),true,&[old.observe,old.accessors[0],old.standard[2],clear,old.accessors[1],checked_u64_to_usize_control_cost().unwrap() as u128,old.read,advance,qbit,error,word,prefix]);
    let finish=frame(&[s::<&mut[u32]>(),2*s::<usize>(),s::<u64>(),s::<CancellationToken<'_>>()],&[s::<usize>(),3*s::<bool>(),2*s::<&[u32]>(),s::<RangeTo<usize>>(),s::<Option<&[u32]>>(),s::<Result<NaturalRef<'_>>>(),s::<NaturalRef<'_>>(),s::<&NaturalRef<'_>>(),s::<u64>()],s::<Result<NaturalRef<'_>>>(),true,&[old.standard[2],add.standard[10],old.construct,old.accessors[1],error]);
    let public=frame(&[2*s::<&NaturalRef<'_>>(),2*s::<&mut[u32]>(),2*s::<&NaturalCapacity>(),s::<CancellationToken<'_>>()],&[s::<Result<()>>(),2*s::<&[u32]>(),s::<Result<(u64,u64,usize,usize)>>(),s::<(u64,u64,usize,usize)>(),2*s::<u64>(),4*s::<usize>(),s::<bool>(),4*s::<&mut[u32]>(),s::<Option<&mut[u32]>>(),s::<Result<(usize,usize)>>(),s::<(usize,usize)>(),2*s::<Result<NaturalRef<'_>>>(),2*s::<NaturalRef<'_>>(),s::<(NaturalRef<'_>,NaturalRef<'_>)>()],s::<Result<(NaturalRef<'_>,NaturalRef<'_>)>>(),true,&[old.observe,preflight,work,finish]);
    Reference {parents:[bits,plan,preflight,words,clear_step,clear,shift,compare,sub,advance,qbit,work,finish,public],all:old.all.max(plan).max(public)}
}
