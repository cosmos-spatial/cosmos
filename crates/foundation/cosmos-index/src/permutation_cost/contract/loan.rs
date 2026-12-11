use core::{mem::MaybeUninit, ops::RangeTo};
use cosmos_foundation::{CancellationToken,Result};
use cosmos_memory::{BufferElement,LoanBuffer};
use super::{Oracle,frame,s};

pub(super) struct LoanReference {
    pub len:u128,pub capacity:u128,pub slice:u128,pub append:u128,pub truncate:u128,
    pub mut_slice:u128,pub fill:u128,
}

pub(super) fn reference<T:BufferElement>(o:&Oracle) -> LoanReference {
    let len = frame(&[s::<&LoanBuffer<'_,T>>()],&[],s::<usize>(),false,&[]);
    let capacity = frame(&[s::<&LoanBuffer<'_,T>>()],&[],s::<usize>(),false,&[]);
    let index = frame(&[s::<&[MaybeUninit<T>]>(),s::<RangeTo<usize>>()],&[],s::<&[MaybeUninit<T>]>(),false,&[]);
    let assume = frame(&[s::<&[MaybeUninit<T>]>()],&[],s::<&[T]>(),false,&[]);
    let prefix = frame(&[s::<&[MaybeUninit<T>]>(),s::<usize>()],&[s::<RangeTo<usize>>(),s::<&[MaybeUninit<T>]>()],s::<&[T]>(),false,&[index,assume]);
    let slice = frame(&[s::<&LoanBuffer<'_,T>>()],&[],s::<&[T]>(),false,&[prefix]);
    let write = frame(&[s::<&mut MaybeUninit<T>>(),s::<T>()],&[],s::<&mut T>(),false,&[]);
    let prefix_append = frame(&[s::<&mut [MaybeUninit<T>]>(),s::<&mut usize>(),s::<T>()],
        &[s::<bool>(),s::<&mut MaybeUninit<T>>(),s::<&mut T>()],s::<Result<()>>(),true,&[write,o.get("error")]);
    let append = frame(&[s::<&mut LoanBuffer<'_,T>>(),s::<T>()],&[],s::<Result<()>>(),true,&[prefix_append]);
    let prefix_truncate = frame(&[s::<&mut usize>(),s::<usize>()],&[s::<bool>()],s::<Result<()>>(),true,&[o.get("error")]);
    let truncate = frame(&[s::<&mut LoanBuffer<'_,T>>(),s::<usize>()],&[],s::<Result<()>>(),true,&[prefix_truncate]);
    let index_mut = frame(&[s::<&mut [MaybeUninit<T>]>(),s::<RangeTo<usize>>()],&[],s::<&mut [MaybeUninit<T>]>(),false,&[]);
    let assume_mut = frame(&[s::<&mut [MaybeUninit<T>]>()],&[],s::<&mut [T]>(),false,&[]);
    let prefix_mut = frame(&[s::<&mut [MaybeUninit<T>]>(),s::<usize>()],&[s::<RangeTo<usize>>(),s::<&mut [MaybeUninit<T>]>()],s::<&mut [T]>(),false,&[index_mut,assume_mut]);
    let mut_slice = frame(&[s::<&mut LoanBuffer<'_,T>>()],&[],s::<&mut [T]>(),false,&[prefix_mut]);
    let fill_step = frame(&[s::<&mut [MaybeUninit<T>]>(),s::<&mut usize>(),s::<usize>(),s::<T>(),s::<CancellationToken<'_>>()],
        &[s::<bool>(),s::<bool>(),s::<bool>(),s::<usize>(),s::<usize>(),s::<usize>(),s::<usize>(),s::<&mut MaybeUninit<T>>(),s::<&mut T>()],
        s::<Result<()>>(),true,&[o.get("token"),write,o.get("error")]);
    let prefix_fill = frame(&[s::<&mut [MaybeUninit<T>]>(),s::<&mut usize>(),s::<usize>(),s::<T>(),s::<CancellationToken<'_>>()],
        &[s::<Result<()>>(),s::<bool>()],s::<Result<()>>(),true,&[fill_step]);
    let fill = frame(&[s::<&mut LoanBuffer<'_,T>>(),s::<usize>(),s::<T>(),s::<CancellationToken<'_>>()],&[],s::<Result<()>>(),true,&[prefix_fill]);
    LoanReference { len,capacity,slice,append,truncate,mut_slice,fill }
}
