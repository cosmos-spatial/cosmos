//! 按真实形参、局部、完整返回及子调用独立建立 u128 图；不读取生产报价。

use core::{alloc::{Layout,LayoutError},mem::{MaybeUninit,size_of},num::TryFromIntError,
    ops::RangeTo,sync::atomic::{AtomicBool,Ordering}};
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result,StorageExtent};
use crate::{BufferElement,BufferLayout,LoanBuffer};

fn s<T>() -> u128 { size_of::<T>() as u128 }

fn frame(parameters: &[u128], locals: &[u128], returned: u128, fallible: bool, children: &[u128]) -> u128 {
    parameters.iter().chain(locals).copied().chain(core::iter::once(returned))
        .chain(core::iter::once(if fallible { s::<Error>() } else { 0 }))
        .try_fold(0u128,u128::checked_add).unwrap()
        .checked_add(children.iter().copied().max().unwrap_or(0)).unwrap()
}

fn error() -> u128 { frame(&[s::<ErrorCode>()],&[],s::<Error>(),false,&[]) }
fn native_binary() -> u128 { frame(&[s::<u64>(),s::<u64>()],&[],s::<Option<u64>>(),false,&[]) }
fn base_binary() -> u128 {
    frame(&[s::<u64>(),s::<u64>()],&[],s::<Option<u64>>(),false,&[native_binary()])
}

fn conversion<S,T>() -> u128 {
    let native = frame(&[s::<S>()],&[],s::<core::result::Result<T,TryFromIntError>>(),false,&[]);
    let ok = frame(&[s::<core::result::Result<T,TryFromIntError>>()],&[],s::<Option<T>>(),false,&[]);
    frame(&[s::<S>()],&[s::<core::result::Result<T,TryFromIntError>>()],s::<Option<T>>(),false,&[native,ok])
}

fn token() -> u128 {
    let load = frame(&[s::<&AtomicBool>(),s::<Ordering>()],&[],s::<bool>(),false,&[]);
    frame(&[s::<CancellationToken<'_>>()],&[s::<Option<&CancellationState>>(),s::<&CancellationState>()],
        s::<bool>(),false,&[load])
}

pub(super) fn layout<T: BufferElement>() -> [u128;3] {
    let ok_u64 = frame(&[s::<Option<u64>>(),s::<Error>()],&[],s::<Result<u64>>(),true,&[]);
    let ok_usize = frame(&[s::<Option<usize>>(),s::<Error>()],&[],s::<Result<usize>>(),true,&[]);
    let align = frame(&[s::<u64>(),s::<u64>()],&[s::<u64>()],s::<Option<u64>>(),false,&[native_binary()]);
    let extent = frame(&[4*s::<u64>(),s::<Error>()],
        &[2*s::<u64>(),s::<usize>(),2*s::<Option<u64>>(),s::<Option<usize>>(),
            2*s::<Result<u64>>(),s::<Result<usize>>(),s::<StorageExtent>()],
        s::<Result<StorageExtent>>(),true,&[base_binary(),align,conversion::<u64,usize>(),ok_u64,ok_usize]);
    let request_size = frame(&[s::<&StorageExtent>()],&[],s::<usize>(),false,&[]);
    let native_layout = frame(&[s::<usize>(),s::<usize>()],&[],
        s::<core::result::Result<Layout,LayoutError>>(),false,&[]);
    let factory = frame(&[s::<u64>()],
        &[s::<Error>(),2*s::<u64>(),s::<StorageExtent>(),s::<Layout>(),2*s::<Option<u64>>(),
            s::<Option<usize>>(),s::<Result<StorageExtent>>(),
            s::<core::result::Result<Layout,LayoutError>>(),2*s::<Result<u64>>(),s::<Result<usize>>()],
        s::<Result<BufferLayout<T>>>(),true,&[error(),conversion::<usize,u64>(),conversion::<u64,usize>(),
            ok_u64,ok_usize,extent,request_size,native_layout,s::<usize>()]);
    let native_size = frame(&[s::<&Layout>()],&[],s::<usize>(),false,&[]);
    let capacity = frame(&[s::<&BufferLayout<T>>()],&[s::<usize>(),s::<usize>()],s::<usize>(),false,
        &[native_size,s::<usize>()]);
    let allocation = frame(&[s::<&BufferLayout<T>>()],&[s::<usize>()],s::<u64>(),false,&[native_size]);
    [factory,capacity,allocation]
}

pub(super) fn loan<T: BufferElement>() -> [u128;7] {
    let len = frame(&[s::<&LoanBuffer<'_,T>>()],&[],s::<usize>(),false,&[]);
    let capacity = frame(&[s::<&LoanBuffer<'_,T>>()],&[],s::<usize>(),false,&[]);
    let index = frame(&[s::<&[MaybeUninit<T>]>(),s::<RangeTo<usize>>()],&[],
        s::<&[MaybeUninit<T>]>(),false,&[]);
    let assume = frame(&[s::<&[MaybeUninit<T>]>()],&[],s::<&[T]>(),false,&[]);
    let prefix = frame(&[s::<&[MaybeUninit<T>]>(),s::<usize>()],
        &[s::<RangeTo<usize>>(),s::<&[MaybeUninit<T>]>()],s::<&[T]>(),false,&[index,assume]);
    let slice = frame(&[s::<&LoanBuffer<'_,T>>()],&[],s::<&[T]>(),false,&[prefix]);
    let write = frame(&[s::<&mut MaybeUninit<T>>(),s::<T>()],&[],s::<&mut T>(),false,&[]);
    let prefix_append = frame(&[s::<&mut [MaybeUninit<T>]>(),s::<&mut usize>(),s::<T>()],
        &[s::<bool>(),s::<&mut MaybeUninit<T>>(),s::<&mut T>()],s::<Result<()>>(),true,&[write,error()]);
    let append = frame(&[s::<&mut LoanBuffer<'_,T>>(),s::<T>()],&[],s::<Result<()>>(),true,&[prefix_append]);
    let prefix_truncate = frame(&[s::<&mut usize>(),s::<usize>()],&[s::<bool>()],
        s::<Result<()>>(),true,&[error()]);
    let truncate = frame(&[s::<&mut LoanBuffer<'_,T>>(),s::<usize>()],&[],
        s::<Result<()>>(),true,&[prefix_truncate]);
    let index_mut = frame(&[s::<&mut [MaybeUninit<T>]>(),s::<RangeTo<usize>>()],&[],
        s::<&mut [MaybeUninit<T>]>(),false,&[]);
    let assume_mut = frame(&[s::<&mut [MaybeUninit<T>]>()],&[],s::<&mut [T]>(),false,&[]);
    let prefix_mut = frame(&[s::<&mut [MaybeUninit<T>]>(),s::<usize>()],
        &[s::<RangeTo<usize>>(),s::<&mut [MaybeUninit<T>]>()],s::<&mut [T]>(),false,&[index_mut,assume_mut]);
    let mut_slice = frame(&[s::<&mut LoanBuffer<'_,T>>()],&[],s::<&mut [T]>(),false,&[prefix_mut]);
    let fill_step = frame(&[s::<&mut [MaybeUninit<T>]>(),s::<&mut usize>(),s::<usize>(),s::<T>(),
        s::<CancellationToken<'_>>()],&[3*s::<bool>(),4*s::<usize>(),
            s::<&mut MaybeUninit<T>>(),s::<&mut T>()],s::<Result<()>>(),true,&[token(),write,error()]);
    let prefix_fill = frame(&[s::<&mut [MaybeUninit<T>]>(),s::<&mut usize>(),s::<usize>(),s::<T>(),
        s::<CancellationToken<'_>>()],&[s::<Result<()>>(),s::<bool>()],s::<Result<()>>(),true,&[fill_step]);
    let fill = frame(&[s::<&mut LoanBuffer<'_,T>>(),s::<usize>(),s::<T>(),s::<CancellationToken<'_>>()],
        &[],s::<Result<()>>(),true,&[prefix_fill]);
    [len,capacity,slice,append,truncate,mut_slice,fill]
}

pub(super) fn two_buffer_query() -> u128 {
    let capacity_error = frame(&[],&[],s::<Error>(),false,&[error()]);
    let ok_or_else = frame(&[s::<Option<u64>>()],&[],s::<Result<u64>>(),true,&[capacity_error]);
    let size = frame(&[],&[s::<usize>(),s::<Option<u64>>()],s::<Result<u64>>(),true,
        &[s::<usize>(),conversion::<usize,u64>(),ok_or_else]);
    let add = frame(&[s::<u64>(),s::<u64>()],&[s::<Option<u64>>()],s::<Result<u64>>(),true,
        &[base_binary(),ok_or_else]);
    let times = frame(&[s::<u64>(),s::<u64>()],&[s::<Option<u64>>()],s::<Result<u64>>(),true,
        &[base_binary(),ok_or_else]);
    let allocation = frame(&[],&[],s::<usize>(),false,&[s::<usize>()]);
    frame(&[],&[17*s::<u64>(),4*s::<u64>(),s::<Result<u64>>()],s::<Result<u64>>(),true,
        &[size,add,times,allocation])
}
