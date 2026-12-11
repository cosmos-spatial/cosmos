//! 乘法七父完整参数、具名局部和完整返回；源码对象费用不代表机器栈。
use cosmos_foundation::{CancellationToken,Error,Result};
use crate::{NaturalRef,NaturalCapacity};
use super::arithmetic::{frame,size};
pub(super) const fn bits(children:&[Option<u64>;5])->Option<u64> {
    frame(&[(2,size::<&NaturalRef<'_>>()),(2,size::<&[u32]>()),(2,size::<usize>()),(3,size::<bool>()),(3,size::<u64>()),(1,size::<Option<u64>>()),(1,size::<Result<u64>>()),(1,size::<Error>())],children)
}
pub(super) const fn plan(children:&[Option<u64>;2])->Option<u64> {
    frame(&[(2,size::<&NaturalRef<'_>>()),(1,size::<Result<u64>>()),(1,size::<u64>()),(2,size::<Result<NaturalCapacity>>()),(1,size::<NaturalCapacity>()),(1,size::<Error>())],children)
}
pub(super) const fn preflight(children:&[Option<u64>;6])->Option<u64> {
    frame(&[(2,size::<&NaturalRef<'_>>()),(3,size::<&[u32]>()),(1,size::<&NaturalCapacity>()),(1,size::<Result<u64>>()),(2,size::<u64>()),(8,size::<usize>()),(8,size::<bool>()),(1,size::<(u64,usize,usize)>()),(1,size::<Result<(u64,usize,usize)>>()),(1,size::<Error>())],children)
}
pub(super) const fn clear(children:&[Option<u64>;4])->Option<u64> {
    frame(&[(2,size::<&mut [u32]>()),(8,size::<usize>()),(1,size::<&mut usize>()),(1,size::<CancellationToken<'_>>()),(5,size::<bool>()),(2,size::<Result<()>>()),(1,size::<Result<bool>>()),(1,size::<Error>())],children)
}
pub(super) const fn step(children:&[Option<u64>;5])->Option<u64> {
    frame(&[(3,size::<&[u32]>()),(3,size::<&mut [u32]>()),(19,size::<usize>()),(2,size::<&mut usize>()),(1,size::<&mut u64>()),(1,size::<CancellationToken<'_>>()),(10,size::<u64>()),(5,size::<u32>()),(22,size::<bool>()),(3,size::<Result<()>>()),(3,size::<Result<u32>>()),(1,size::<Result<bool>>()),(1,size::<Error>())],children)
}
pub(super) const fn finish(children:&[Option<u64>;6])->Option<u64> {
    frame(&[(1,size::<&mut [u32]>()),(5,size::<usize>()),(2,size::<u64>()),(1,size::<CancellationToken<'_>>()),(8,size::<bool>()),(2,size::<&[u32]>()),(1,size::<Result<u32>>()),(1,size::<u32>()),(1,size::<core::ops::RangeTo<usize>>()),(1,size::<Option<&[u32]>>()),(2,size::<Result<NaturalRef<'_>>>()),(1,size::<NaturalRef<'_>>()),(1,size::<&NaturalRef<'_>>()),(1,size::<Error>())],children)
}
pub(super) const fn mul(children:&[Option<u64>;8])->Option<u64> {
    frame(&[(2,size::<&NaturalRef<'_>>()),(4,size::<&mut [u32]>()),(1,size::<&NaturalCapacity>()),(1,size::<CancellationToken<'_>>()),(1,size::<Result<()>>()),(3,size::<&[u32]>()),(1,size::<Result<(u64,usize,usize)>>()),(1,size::<(u64,usize,usize)>()),(6,size::<usize>()),(2,size::<u64>()),(3,size::<&mut usize>()),(1,size::<&mut u64>()),(2,size::<Result<bool>>()),(8,size::<bool>()),(2,size::<Result<NaturalRef<'_>>>()),(1,size::<NaturalRef<'_>>()),(1,size::<Error>())],children)
}
