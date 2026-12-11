//! 十四父完整H；参数、具名局部、完整返回与错误均计，非机器栈证明。
use core::{cmp::Ordering,ops::RangeTo};
use core::num::NonZeroU32;
use cosmos_foundation::{CancellationToken,Error,Result};
use crate::{NaturalRef,NaturalCapacity};
use super::arithmetic::{frame,size};
pub(super) const fn bits(children:&[Option<u64>;5])->Option<u64> {
    frame(&[(2,size::<&NaturalRef<'_>>()),(2,size::<&[u32]>()),(2,size::<usize>()),(2,size::<bool>()),(3,size::<u64>()),(1,size::<Option<u64>>()),(1,size::<(u64,u64)>()),(1,size::<Result<(u64,u64)>>()),(1,size::<Error>())],children)
}
pub(super) const fn plan(children:&[Option<u64>;2])->Option<u64> {
    frame(&[(2,size::<&NaturalRef<'_>>()),(1,size::<Result<(u64,u64)>>()),(1,size::<(u64,u64)>()),(2,size::<u64>()),(2,size::<Result<NaturalCapacity>>()),(2,size::<NaturalCapacity>()),(1,size::<(NaturalCapacity,NaturalCapacity)>()),(1,size::<Result<(NaturalCapacity,NaturalCapacity)>>()),(1,size::<Error>())],children)
}
pub(super) const fn preflight(children:&[Option<u64>;7])->Option<u64> {
    frame(&[(2,size::<&NaturalRef<'_>>()),(3,size::<&[u32]>()),(2,size::<&NaturalCapacity>()),(1,size::<Result<(u64,u64)>>()),(1,size::<(u64,u64)>()),(4,size::<u64>()),(6,size::<usize>()),(5,size::<bool>()),(1,size::<Result<usize>>()),(1,size::<(u64,u64,usize,usize)>()),(1,size::<Result<(u64,u64,usize,usize)>>()),(1,size::<Error>())],children)
}
pub(super) const fn words(children:&[Option<u64>;3])->Option<u64> {
    frame(&[(2,size::<u64>()),(1,size::<Option<u64>>()),(1,size::<Option<usize>>()),(1,size::<usize>()),(1,size::<Result<usize>>()),(1,size::<Error>())],children)
}
pub(super) const fn clear_step(children:&[Option<u64>;4])->Option<u64> {
    frame(&[(2,size::<&mut[u32]>()),(8,size::<usize>()),(1,size::<&mut usize>()),(1,size::<CancellationToken<'_>>()),(5,size::<bool>()),(2,size::<Result<()>>()),(1,size::<Result<bool>>()),(1,size::<Error>())],children)
}
pub(super) const fn clear(children:&[Option<u64>;1])->Option<u64> {
    frame(&[(2,size::<&mut[u32]>()),(2,size::<usize>()),(1,size::<CancellationToken<'_>>()),(1,size::<&mut usize>()),(1,size::<Result<bool>>()),(1,size::<bool>()),(1,size::<Result<()>>()),(1,size::<Error>())],children)
}
pub(super) const fn shift(children:&[Option<u64>;5])->Option<u64> {
    frame(&[(2,size::<&mut[u32]>()),(1,size::<&[u32]>()),(8,size::<usize>()),(2,size::<&mut usize>()),(1,size::<&mut u64>()),(1,size::<CancellationToken<'_>>()),(8,size::<bool>()),(7,size::<u64>()),(2,size::<u32>()),(1,size::<Result<u32>>()),(2,size::<Result<()>>()),(1,size::<Result<bool>>()),(1,size::<Error>())],children)
}
pub(super) const fn compare(children:&[Option<u64>;3])->Option<u64> {
    frame(&[(3,size::<&[u32]>()),(2,size::<usize>()),(1,size::<CancellationToken<'_>>()),(1,size::<RangeTo<usize>>()),(1,size::<Option<&[u32]>>()),(1,size::<&mut usize>()),(1,size::<Result<Option<Ordering>>>()),(1,size::<Option<Ordering>>()),(1,size::<Ordering>()),(1,size::<Result<Ordering>>()),(1,size::<Error>())],children)
}
pub(super) const fn sub(children:&[Option<u64>;5])->Option<u64> {
    frame(&[(2,size::<&[u32]>()),(2,size::<&mut[u32]>()),(9,size::<usize>()),(2,size::<&mut usize>()),(1,size::<&mut u64>()),(1,size::<CancellationToken<'_>>()),(8,size::<u64>()),(3,size::<u32>()),(11,size::<bool>()),(2,size::<Result<()>>()),(2,size::<Result<u32>>()),(1,size::<Result<bool>>()),(1,size::<Error>())],children)
}
pub(super) const fn advance(children:&[Option<u64>;5])->Option<u64> {
    frame(&[(2,size::<&[u32]>()),(3,size::<&mut[u32]>()),(3,size::<usize>()),(3,size::<u64>()),(5,size::<&mut usize>()),(2,size::<&mut u64>()),(1,size::<CancellationToken<'_>>()),(6,size::<bool>()),(1,size::<Result<()>>()),(3,size::<Result<bool>>()),(1,size::<Result<Ordering>>()),(1,size::<Ordering>()),(1,size::<Error>())],children)
}
pub(super) const fn qbit(children:&[Option<u64>;4])->Option<u64> {
    frame(&[(2,size::<&mut[u32]>()),(1,size::<&[u32]>()),(3,size::<usize>()),(4,size::<u32>()),(5,size::<bool>()),(1,size::<&mut usize>()),(2,size::<Result<()>>()),(1,size::<Result<u32>>()),(1,size::<Error>())],children)
}
/// 单字分支子链串行复用读写、观察和前缀清零，完整返回槽同样计入。
pub(super) const fn word(children: &[Option<u64>; 6]) -> Option<u64> {
    frame(&[
        (1, size::<&[u32]>()), (1, size::<NonZeroU32>()),
        (1, size::<Option<&mut [u32]>>()), (1, size::<&mut [u32]>()),
        (1, size::<CancellationToken<'_>>()), (3, size::<usize>()),
        (3, size::<u64>()), (2, size::<u32>()), (3, size::<bool>()),
        (1, size::<&&mut [u32]>()), (1, size::<&mut &mut [u32]>()),
        (1, size::<Result<u32>>()), (1, size::<Result<()>>()),
        (1, size::<(usize, usize)>()), (1, size::<Result<(usize, usize)>>()),
        (1, size::<Error>()),
    ], children)
}
/// 前缀构造串行调用换算、读、写及取消，循环进度只保留一份。
pub(super) const fn prefix(children: &[Option<u64>; 6]) -> Option<u64> {
    frame(&[
        (1, size::<&[u32]>()), (2, size::<u64>()), (1, size::<&mut [u32]>()),
        (1, size::<CancellationToken<'_>>()), (8, size::<usize>()), (2, size::<Option<usize>>()),
        (3, size::<u32>()), (7, size::<bool>()),
        (2, size::<Result<u32>>()), (2, size::<Result<()>>()),
        (1, size::<Result<usize>>()), (1, size::<Error>()),
    ], children)
}
pub(super) const fn work(children:&[Option<u64>;12])->Option<u64> {
    frame(&[(2,size::<&NaturalRef<'_>>()),(1,size::<Option<&mut[u32]>>()),(5,size::<&mut[u32]>()),(1,size::<CancellationToken<'_>>()),(3,size::<&[u32]>()),(8,size::<usize>()),(8,size::<u64>()),(4,size::<u32>()),(10,size::<bool>()),(2,size::<&mut Option<&mut[u32]>>()),(2,size::<&mut &mut[u32]>()),(2,size::<&mut usize>()),(1,size::<Option<usize>>()),(1,size::<Result<u32>>()),(1,size::<Result<bool>>()),(7,size::<Result<()>>()),(1,size::<Result<usize>>()),(1,size::<(usize,usize)>()),(1,size::<Result<(usize,usize)>>()),(1,size::<Error>()),(1,size::<&u32>()),(1,size::<Option<NonZeroU32>>()),(1,size::<Result<NonZeroU32>>()),(1,size::<NonZeroU32>())],children)
}
pub(super) const fn finish(children:&[Option<u64>;5])->Option<u64> {
    frame(&[(1,size::<&mut[u32]>()),(3,size::<usize>()),(2,size::<u64>()),(1,size::<CancellationToken<'_>>()),(3,size::<bool>()),(2,size::<&[u32]>()),(1,size::<RangeTo<usize>>()),(1,size::<Option<&[u32]>>()),(2,size::<Result<NaturalRef<'_>>>()),(1,size::<NaturalRef<'_>>()),(1,size::<&NaturalRef<'_>>()),(1,size::<Error>())],children)
}
pub(super) const fn public(children:&[Option<u64>;4])->Option<u64> {
    frame(&[(2,size::<&NaturalRef<'_>>()),(6,size::<&mut[u32]>()),(2,size::<&NaturalCapacity>()),(1,size::<CancellationToken<'_>>()),(1,size::<Result<()>>()),(2,size::<&[u32]>()),(1,size::<Result<(u64,u64,usize,usize)>>()),(1,size::<(u64,u64,usize,usize)>()),(2,size::<u64>()),(4,size::<usize>()),(1,size::<bool>()),(1,size::<Option<&mut[u32]>>()),(1,size::<Result<(usize,usize)>>()),(1,size::<(usize,usize)>()),(2,size::<Result<NaturalRef<'_>>>()),(2,size::<NaturalRef<'_>>()),(1,size::<(NaturalRef<'_>,NaturalRef<'_>)>()),(1,size::<Result<(NaturalRef<'_>,NaturalRef<'_>)>>()),(1,size::<Error>())],children)
}
