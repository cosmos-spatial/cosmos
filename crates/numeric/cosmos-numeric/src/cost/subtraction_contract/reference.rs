//! 按实际形参、保留局部和完整返回独立重建五父，不读新报价作expected。

use core::{cmp::Ordering,ops::RangeTo};
use cosmos_foundation::{CancellationToken, Result, error_new_control_cost};
use crate::{NaturalRef, NaturalCapacity};
use crate::cost::{contract::reference::{s,frame,model as old_model},
    addition_contract::reference::model as add_model};

pub(crate) struct Reference {
    pub(crate) parents: [u128;5],
    pub(crate) all: u128,
}

pub(crate) fn model() -> Reference {
    let old = old_model();
    let addition = add_model();
    let error = error_new_control_cost().unwrap() as u128;
    let plan = frame(&[s::<&NaturalRef<'_>>()],
        &[s::<u64>(),s::<Result<NaturalCapacity>>(),s::<NaturalCapacity>()],
        s::<Result<NaturalCapacity>>(),true,&[old.accessors[1],old.capacity]);
    let preflight = frame(&[s::<&NaturalRef<'_>>(),s::<&[u32]>(),s::<&NaturalCapacity>()],
        &[2*s::<u64>(),2*s::<usize>(),2*s::<bool>()],s::<Result<u64>>(),true,
        &[old.accessors[1],old.accessors[2],old.accessors[3],old.standard[2],error]);
    let step = frame(&[2*s::<&[u32]>(),s::<&mut [u32]>(),2*s::<&mut usize>(),s::<&mut u64>(),s::<CancellationToken<'_>>()],
        &[s::<Result<()>>(),8*s::<usize>(),10*s::<bool>(),2*s::<Result<u32>>(),3*s::<u32>(),
            7*s::<u64>(),s::<&mut [u32]>(),s::<Result<()>>()],s::<Result<bool>>(),true,
        &[old.observe,old.standard[2],old.read,addition.parents[3],error]);
    let finish = frame(&[s::<&mut [u32]>(),2*s::<usize>(),2*s::<u64>(),s::<CancellationToken<'_>>()],
        &[3*s::<bool>(),2*s::<&[u32]>(),s::<RangeTo<usize>>(),s::<Option<&[u32]>>(),
            s::<Result<NaturalRef<'_>>>(),s::<NaturalRef<'_>>(),s::<&NaturalRef<'_>>(),s::<u64>()],
        s::<Result<NaturalRef<'_>>>(),true,&[addition.standard[10],old.construct,old.accessors[1],error]);
    let subtract = frame(&[2*s::<&NaturalRef<'_>>(),s::<&mut [u32]>(),s::<&NaturalCapacity>(),s::<CancellationToken<'_>>()],
        &[s::<Result<()>>(),3*s::<&[u32]>(),s::<Result<u64>>(),2*s::<u64>(),2*s::<usize>(),
            2*s::<&mut usize>(),s::<&mut u64>(),s::<Result<Ordering>>(),s::<Ordering>(),
            s::<Result<bool>>(),s::<bool>(),2*s::<&mut [u32]>(),s::<Result<NaturalRef<'_>>>(),s::<NaturalRef<'_>>()],
        s::<Result<NaturalRef<'_>>>(),true,&[old.observe,preflight,old.compare,old.accessors[0],step,finish,error]);
    Reference { parents:[plan,preflight,step,finish,subtract],all:old.all.max(plan).max(subtract) }
}
