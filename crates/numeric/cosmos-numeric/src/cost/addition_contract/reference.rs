//! 独立 u128 参考：按参数/局部/返回重建，不读取新增生产报价作为 expected。

use core::ops::{Range,RangeTo};
use cosmos_foundation::{CancellationToken,Result,checked_u64_binary_control_cost,error_new_control_cost};
use crate::{NaturalRef,NaturalCapacity};
use crate::cost::contract::reference::{s,frame,model as old_model};

pub(crate) struct Reference {
    pub(crate) standard: [u128;11],
    pub(crate) parents: [u128;7],
    pub(crate) all: u128,
}

pub(crate) fn model() -> Reference {
    let old = old_model();
    let error = error_new_control_cost().unwrap() as u128;
    let intr_mut = frame(&[s::<&mut [u32]>(),s::<usize>()],&[],s::<&mut u32>(),false,&[]);
    let index_mut = frame(&[s::<usize>(),s::<&mut [u32]>()],
        &[s::<&[u32]>(),s::<usize>(),s::<bool>(),s::<&mut u32>()],s::<Option<&mut u32>>(),false,&[old.standard[2],intr_mut]);
    let get_mut = frame(&[s::<&mut [u32]>(),s::<usize>()],&[],s::<Option<&mut u32>>(),false,&[index_mut]);
    let sub_intr = frame(&[s::<usize>(),s::<usize>()],&[],s::<usize>(),false,&[]);
    let checked_sub = frame(&[s::<usize>(),s::<usize>()],&[s::<bool>(),s::<usize>()],s::<Option<usize>>(),false,&[sub_intr]);
    let offset = frame(&[s::<*const u32>(),s::<usize>()],&[],s::<*const u32>(),false,&[]);
    let aggregate = frame(&[s::<*const u32>(),s::<usize>()],&[],s::<*const [u32]>(),false,&[]);
    let offset_len = frame(&[s::<*const [u32]>(),s::<usize>(),s::<usize>()],
        &[s::<*const u32>(),s::<*const u32>()],s::<*const [u32]>(),false,&[offset,aggregate]);
    let range = frame(&[s::<Range<usize>>(),s::<&[u32]>()],
        &[s::<Option<usize>>(),2*s::<usize>(),2*s::<bool>(),2*s::<*const [u32]>(),s::<&[u32]>()],
        s::<Option<&[u32]>>(),false,&[checked_sub,old.standard[2],offset_len]);
    let range_to = frame(&[s::<RangeTo<usize>>(),s::<&[u32]>()],&[s::<Range<usize>>()],s::<Option<&[u32]>>(),false,&[range]);
    let slice_to = frame(&[s::<&[u32]>(),s::<RangeTo<usize>>()],&[],s::<Option<&[u32]>>(),false,&[range_to]);
    let bits = frame(&[2*s::<&NaturalRef<'_>>()],&[4*s::<u64>(),s::<bool>(),s::<Option<u64>>()],s::<Result<u64>>(),true,
        &[old.accessors[1],checked_u64_binary_control_cost().unwrap() as u128,error]);
    let plan = frame(&[2*s::<&NaturalRef<'_>>()],&[s::<Result<u64>>(),s::<u64>(),s::<Result<NaturalCapacity>>(),s::<NaturalCapacity>()],
        s::<Result<NaturalCapacity>>(),true,&[bits,old.capacity]);
    let preflight = frame(&[2*s::<&NaturalRef<'_>>(),s::<&[u32]>(),s::<&NaturalCapacity>()],
        &[s::<Result<u64>>(),2*s::<u64>(),2*s::<usize>(),2*s::<bool>()],s::<Result<u64>>(),true,
        &[bits,old.accessors[2],old.accessors[3],old.standard[2],error]);
    let write = frame(&[s::<&mut [u32]>(),s::<usize>(),s::<u32>()],
        &[s::<&mut [u32]>(),s::<Option<&mut u32>>(),s::<&mut u32>()],s::<Result<()>>(),true,&[get_mut,error]);
    let step = frame(&[2*s::<&[u32]>(),s::<&mut [u32]>(),2*s::<&mut usize>(),s::<&mut u64>(),s::<CancellationToken<'_>>()],
        &[s::<Result<()>>(),9*s::<usize>(),10*s::<bool>(),2*s::<Result<u32>>(),3*s::<u32>(),7*s::<u64>(),
            s::<&mut [u32]>(),s::<Result<()>>()],s::<Result<bool>>(),true,&[old.observe,old.standard[2],old.read,write,error]);
    let finish = frame(&[s::<&mut [u32]>(),2*s::<usize>(),2*s::<u64>(),s::<CancellationToken<'_>>()],
        &[2*s::<bool>(),s::<u32>(),s::<&mut [u32]>(),s::<Result<()>>(),s::<usize>(),2*s::<&[u32]>(),
            s::<RangeTo<usize>>(),s::<Option<&[u32]>>(),s::<Result<NaturalRef<'_>>>(),s::<NaturalRef<'_>>(),
            s::<&NaturalRef<'_>>(),s::<u64>()],s::<Result<NaturalRef<'_>>>(),true,&[write,slice_to,old.construct,old.accessors[1],error]);
    let add = frame(&[2*s::<&NaturalRef<'_>>(),s::<&mut [u32]>(),s::<&NaturalCapacity>(),s::<CancellationToken<'_>>()],
        &[s::<Result<()>>(),3*s::<&[u32]>(),s::<Result<u64>>(),2*s::<u64>(),2*s::<usize>(),
            2*s::<&mut [u32]>(),2*s::<&mut usize>(),s::<&mut u64>(),s::<Result<bool>>(),s::<bool>(),
            s::<Result<NaturalRef<'_>>>(),s::<NaturalRef<'_>>()],s::<Result<NaturalRef<'_>>>(),true,
        &[old.observe,preflight,old.accessors[0],step,finish]);
    Reference { standard:[intr_mut,index_mut,get_mut,sub_intr,checked_sub,offset,aggregate,offset_len,range,range_to,slice_to],
        parents:[bits,plan,preflight,write,step,finish,add],all:old.all.max(plan).max(add) }
}
