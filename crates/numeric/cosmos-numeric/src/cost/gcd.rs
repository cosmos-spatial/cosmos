//! GCD 完整源码槽，包括完整 Option、Result、tuple 及传播 Error。
use core::ops::RangeTo;
use cosmos_foundation::{CancellationToken,Error,Result};
use crate::{NaturalRef,NaturalCapacity};
use super::arithmetic::{frame,size};
pub(super) const fn bits(c:&[Option<u64>;3])->Option<u64> {frame(&[(2,size::<&NaturalRef<'_>>()),(4,size::<u64>()),(1,size::<bool>()),(1,size::<Option<u64>>()),(1,size::<(u64,u64)>()),(1,size::<Result<(u64,u64)>>()),(1,size::<Error>())],c)}
pub(super) const fn plan(c:&[Option<u64>;2])->Option<u64> {frame(&[(2,size::<&NaturalRef<'_>>()),(1,size::<Result<(u64,u64)>>()),(1,size::<(u64,u64)>()),(2,size::<u64>()),(2,size::<Result<NaturalCapacity>>()),(2,size::<NaturalCapacity>()),(1,size::<(NaturalCapacity,NaturalCapacity)>()),(1,size::<Result<(NaturalCapacity,NaturalCapacity)>>()),(1,size::<Error>())],c)}
pub(super) const fn check(c:&[Option<u64>;5])->Option<u64> {frame(&[(2,size::<&NaturalRef<'_>>()),(4,size::<&[u32]>()),(2,size::<&NaturalCapacity>()),(4,size::<u64>()),(6,size::<usize>()),(6,size::<bool>()),(2,size::<(u64,u64)>()),(2,size::<Result<(u64,u64)>>()),(1,size::<Error>())],c)}
pub(super) const fn copy_step(c:&[Option<u64>;5])->Option<u64> {frame(&[(1,size::<&[u32]>()),(2,size::<&mut[u32]>()),(1,size::<&mut usize>()),(1,size::<CancellationToken<'_>>()),(8,size::<usize>()),(5,size::<bool>()),(1,size::<Result<u32>>()),(1,size::<u32>()),(2,size::<Result<()>>()),(1,size::<Result<bool>>()),(1,size::<Error>())],c)}
pub(super) const fn copy(c:&[Option<u64>;2])->Option<u64> {frame(&[(1,size::<&[u32]>()),(2,size::<&mut[u32]>()),(1,size::<CancellationToken<'_>>()),(2,size::<usize>()),(1,size::<&mut usize>()),(1,size::<Result<bool>>()),(1,size::<bool>()),(1,size::<Result<usize>>()),(1,size::<Error>())],c)}
pub(super) const fn prefix(c:&[Option<u64>;4])->Option<u64> {frame(&[(2,size::<&[u32]>()),(1,size::<usize>()),(2,size::<u64>()),(1,size::<CancellationToken<'_>>()),(1,size::<RangeTo<usize>>()),(1,size::<Option<&[u32]>>()),(2,size::<Result<NaturalRef<'_>>>()),(1,size::<NaturalRef<'_>>()),(1,size::<&NaturalRef<'_>>()),(1,size::<bool>()),(1,size::<Error>())],c)}
pub(super) const fn remainder(c:&[Option<u64>;7])->Option<u64> {frame(&[(2,size::<&NaturalRef<'_>>()),(3,size::<&mut[u32]>()),(1,size::<&NaturalCapacity>()),(1,size::<CancellationToken<'_>>()),(1,size::<&[u32]>()),(2,size::<u64>()),(6,size::<usize>()),(4,size::<bool>()),(1,size::<Result<()>>()),(1,size::<Result<(u64,u64)>>()),(1,size::<(u64,u64)>()),(1,size::<Option<&mut[u32]>>()),(1,size::<Result<(usize,usize)>>()),(1,size::<(usize,usize)>()),(2,size::<Result<usize>>()),(1,size::<Result<NaturalRef<'_>>>()),(1,size::<Error>())],c)}
/// 从高字向低字装入小端前缀。
pub(super) const fn pack(c: &[Option<u64>; 2]) -> Option<u64> {
    frame(&[
        (2, size::<&[u32]>()), (1, size::<usize>()), (1, size::<RangeTo<usize>>()),
        (1, size::<Option<&[u32]>>()), (1, size::<Result<&[u32]>>()),
        (1, size::<core::slice::Iter<'_, u32>>()),
        (1, size::<core::iter::Rev<core::slice::Iter<'_, u32>>>()),
        (1, size::<Option<&u32>>()), (1, size::<&u32>()),
        (1, size::<u128>()), (1, size::<Result<u128>>()), (1, size::<Error>()),
    ], c)
}
pub(super) const fn finish_short(c: &[Option<u64>; 4]) -> Option<u64> {
    frame(&[
        (2, size::<u128>()), (2, size::<&mut [u32]>()), (1, size::<CancellationToken<'_>>()),
        (3, size::<usize>()), (1, size::<bool>()), (2, size::<core::ops::Range<usize>>()),
        (1, size::<Option<usize>>()), (3, size::<u32>()),
        (2, size::<Result<()>>()), (1, size::<Result<usize>>()), (1, size::<Error>()),
    ], c)
}
pub(super) const fn short(c: &[Option<u64>; 3]) -> Option<u64> {
    frame(&[
        (2, size::<&mut [u32]>()), (2, size::<&[u32]>()), (2, size::<usize>()),
        (1, size::<CancellationToken<'_>>()), (3, size::<u128>()), (3, size::<u64>()),
        (2, size::<Result<u128>>()), (2, size::<Result<()>>()),
        (1, size::<Result<usize>>()), (1, size::<Error>()),
    ], c)
}
pub(super) const fn work(c:&[Option<u64>;4])->Option<u64> {frame(&[(6,size::<&mut[u32]>()),(3,size::<usize>()),(1,size::<u64>()),(1,size::<&NaturalCapacity>()),(1,size::<CancellationToken<'_>>()),(1,size::<Result<()>>()),(3,size::<bool>()),(4,size::<&[u32]>()),(3,size::<Result<NaturalRef<'_>>>()),(2,size::<NaturalRef<'_>>()),(2,size::<&NaturalRef<'_>>()),(3,size::<Result<usize>>()),(1,size::<Error>())],c)}
pub(super) const fn public(c:&[Option<u64>;6])->Option<u64> {frame(&[(3,size::<&NaturalRef<'_>>()),(10,size::<&mut[u32]>()),(2,size::<&NaturalCapacity>()),(1,size::<CancellationToken<'_>>()),(8,size::<&[u32]>()),(2,size::<u64>()),(3,size::<usize>()),(1,size::<Result<()>>()),(1,size::<Result<(u64,u64)>>()),(1,size::<(u64,u64)>()),(3,size::<Result<usize>>()),(3,size::<Result<NaturalRef<'_>>>()),(1,size::<NaturalRef<'_>>()),(1,size::<Error>())],c)}
