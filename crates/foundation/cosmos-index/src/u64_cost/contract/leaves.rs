use core::{alloc::{Layout,LayoutError},mem::MaybeUninit,num::TryFromIntError,ops::RangeTo,sync::atomic::{AtomicBool,Ordering}};
use cosmos_foundation::{CancellationState,CancellationToken,Error,ErrorCode,Result,StorageExtent};
use cosmos_memory::{BufferElement,BufferLayout,LoanBuffer};
use super::{Oracle,s};

pub(crate) fn populate(o: &mut Oracle) {
    o.frame("error",&[s::<ErrorCode>()],&[],s::<Error>(),false,&[]);
    o.frame("atomic_load",&[s::<&AtomicBool>(),s::<Ordering>()],&[],s::<bool>(),false,&[]);
    o.frame("token",&[s::<CancellationToken<'_>>()],&[s::<Option<&CancellationState>>(),s::<&CancellationState>()],s::<bool>(),false,&["atomic_load"]);
    o.frame("observe",&[s::<CancellationToken<'_>>()],&[s::<bool>()],s::<Result<()>>(),true,&["token","error"]);
    o.frame("get",&[s::<&[u64]>(),s::<usize>()],&[],s::<Option<&u64>>(),false,&[]);
    o.frame("read",&[s::<&[u64]>(),s::<usize>()],&[s::<Option<&u64>>(),s::<u64>()],s::<Result<u64>>(),true,&["get","error"]);
    o.frame("native_to_usize",&[s::<u64>()],&[],s::<core::result::Result<usize,TryFromIntError>>(),false,&[]);
    o.frame("ok_usize",&[s::<core::result::Result<usize,TryFromIntError>>()],&[],s::<Option<usize>>(),false,&[]);
    o.frame("base_to_usize",&[s::<u64>()],&[s::<core::result::Result<usize,TryFromIntError>>()],s::<Option<usize>>(),false,&["native_to_usize","ok_usize"]);
    o.frame("native_to_u64",&[s::<usize>()],&[],s::<core::result::Result<u64,TryFromIntError>>(),false,&[]);
    o.frame("ok_u64",&[s::<core::result::Result<u64,TryFromIntError>>()],&[],s::<Option<u64>>(),false,&[]);
    o.frame("base_to_u64",&[s::<usize>()],&[s::<core::result::Result<u64,TryFromIntError>>()],s::<Option<u64>>(),false,&["native_to_u64","ok_u64"]);
    o.frame("to_usize",&[s::<u64>()],&[s::<Option<usize>>(),s::<usize>()],s::<Result<usize>>(),true,&["base_to_usize","error"]);
    o.frame("to_u64",&[s::<usize>()],&[s::<Option<u64>>(),s::<u64>()],s::<Result<u64>>(),true,&["base_to_u64","error"]);
    o.frame("native_add",&[s::<u64>(),s::<u64>()],&[],s::<Option<u64>>(),false,&[]);
    o.frame("native_mul",&[s::<u64>(),s::<u64>()],&[],s::<Option<u64>>(),false,&[]);
    o.frame("base_add",&[s::<u64>(),s::<u64>()],&[],s::<Option<u64>>(),false,&["native_add"]);
    o.frame("base_mul",&[s::<u64>(),s::<u64>()],&[],s::<Option<u64>>(),false,&["native_mul"]);
    o.frame("count",&[s::<u64>()],&[s::<Option<u64>>(),s::<u64>()],s::<Result<u64>>(),true,&["base_add","error"]);
    o.frame("loan_len",&[s::<&LoanBuffer<'_,u64>>()],&[],s::<usize>(),false,&[]);
    o.frame("loan_capacity",&[s::<&LoanBuffer<'_,u64>>()],&[],s::<usize>(),false,&[]);
    o.frame("prefix_index",&[s::<&[MaybeUninit<u64>]>(),s::<RangeTo<usize>>()],&[],s::<&[MaybeUninit<u64>]>(),false,&[]);
    o.frame("assume_init",&[s::<&[MaybeUninit<u64>]>()],&[],s::<&[u64]>(),false,&[]);
    o.frame("prefix_slice",&[s::<&[MaybeUninit<u64>]>(),s::<usize>()],&[s::<RangeTo<usize>>(),s::<&[MaybeUninit<u64>]>()],s::<&[u64]>(),false,&["prefix_index","assume_init"]);
    o.frame("loan_slice",&[s::<&LoanBuffer<'_,u64>>()],&[],s::<&[u64]>(),false,&["prefix_slice"]);
    o.frame("write",&[s::<&mut MaybeUninit<u64>>(),s::<u64>()],&[],s::<&mut u64>(),false,&[]);
    o.frame("prefix_append",&[s::<&mut [MaybeUninit<u64>]>(),s::<&mut usize>(),s::<u64>()],&[s::<bool>(),s::<&mut MaybeUninit<u64>>(),s::<&mut u64>()],s::<Result<()>>(),true,&["write","error"]);
    o.frame("loan_append",&[s::<&mut LoanBuffer<'_,u64>>(),s::<u64>()],&[],s::<Result<()>>(),true,&["prefix_append"]);
    o.frame("prefix_truncate",&[s::<&mut usize>(),s::<usize>()],&[s::<bool>()],s::<Result<()>>(),true,&["error"]);
    o.frame("loan_truncate",&[s::<&mut LoanBuffer<'_,u64>>(),s::<usize>()],&[],s::<Result<()>>(),true,&["prefix_truncate"]);
    layout::<u64>(o);
}

/// 同一独立Layout参考按实际T重建完整Result，不复制u8或依赖数值巧合。
pub(crate) fn layout<T: BufferElement>(o: &mut Oracle) {
    o.frame("option_ok_u64",&[s::<Option<u64>>(),s::<Error>()],&[],s::<Result<u64>>(),true,&[]);
    o.frame("option_ok_usize",&[s::<Option<usize>>(),s::<Error>()],&[],s::<Result<usize>>(),true,&[]);
    o.frame("align",&[s::<u64>(),s::<u64>()],&[s::<u64>()],s::<Option<u64>>(),false,&["native_add"]);
    o.frame("extent",&[4*s::<u64>(),s::<Error>()],&[2*s::<u64>(),s::<usize>(),2*s::<Option<u64>>(),s::<Option<usize>>(),2*s::<Result<u64>>(),s::<Result<usize>>(),s::<StorageExtent>()],s::<Result<StorageExtent>>(),true,&["base_mul","align","base_to_usize","option_ok_u64","option_ok_usize"]);
    o.frame("request_size",&[s::<&StorageExtent>()],&[],s::<usize>(),false,&[]);
    o.frame("native_layout",&[s::<usize>(),s::<usize>()],&[],s::<core::result::Result<Layout,LayoutError>>(),false,&[]);
    o.frame("size_or_align",&[],&[],s::<usize>(),false,&[]);
    o.frame("layout",&[s::<u64>()],&[s::<Error>(),2*s::<u64>(),s::<StorageExtent>(),s::<Layout>(),2*s::<Option<u64>>(),s::<Option<usize>>(),s::<Result<StorageExtent>>(),s::<core::result::Result<Layout,LayoutError>>(),2*s::<Result<u64>>(),s::<Result<usize>>()],s::<Result<BufferLayout<T>>>(),true,&["error","base_to_u64","base_to_usize","option_ok_u64","option_ok_usize","extent","request_size","native_layout","size_or_align"]);
}
