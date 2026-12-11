//! 七个加法父帧；完整参数、具名引用/局部、完整返回及互斥错误逐项计量。
//! H 加最深串行子链，所有 None/尺寸/乘加溢出严格传播；仅 const 消费。

use cosmos_foundation::{CancellationToken, Error, Result};
use crate::{NaturalRef, NaturalCapacity};
use super::arithmetic::{frame, size};

pub(super) const fn bits(children: &[Option<u64>;3]) -> Option<u64> {
    frame(&[(2,size::<&NaturalRef<'_>>()),(4,size::<u64>()),(1,size::<bool>()),
        (1,size::<Option<u64>>()),(1,size::<Result<u64>>()),(1,size::<Error>())], children)
}
pub(super) const fn plan(children: &[Option<u64>;2]) -> Option<u64> {
    frame(&[(2,size::<&NaturalRef<'_>>()),(1,size::<Result<u64>>()),(1,size::<u64>()),
        (2,size::<Result<NaturalCapacity>>()),(1,size::<NaturalCapacity>()),(1,size::<Error>())], children)
}
pub(super) const fn preflight(children: &[Option<u64>;5]) -> Option<u64> {
    frame(&[(2,size::<&NaturalRef<'_>>()),(1,size::<&[u32]>()),(1,size::<&NaturalCapacity>()),
        (2,size::<Result<u64>>()),(2,size::<u64>()),(2,size::<usize>()),
        (2,size::<bool>()),(1,size::<Error>())], children)
}
pub(super) const fn write(children: &[Option<u64>;2]) -> Option<u64> {
    frame(&[(2,size::<&mut [u32]>()),(1,size::<usize>()),(1,size::<u32>()),
        (1,size::<Option<&mut u32>>()),(1,size::<&mut u32>()),
        (1,size::<Result<()>>()),(1,size::<Error>())], children)
}
pub(super) const fn step(children: &[Option<u64>;5]) -> Option<u64> {
    frame(&[(2,size::<&[u32]>()),(2,size::<&mut [u32]>()),(2,size::<&mut usize>()),
        (1,size::<&mut u64>()),(1,size::<CancellationToken<'_>>()),(2,size::<Result<()>>()),
        (9,size::<usize>()),(10,size::<bool>()),(2,size::<Result<u32>>()),(3,size::<u32>()),
        (7,size::<u64>()),(1,size::<Result<bool>>()),(1,size::<Error>())], children)
}
pub(super) const fn finish(children: &[Option<u64>;5]) -> Option<u64> {
    frame(&[(2,size::<&mut [u32]>()),(3,size::<usize>()),(3,size::<u64>()),
        (1,size::<CancellationToken<'_>>()),(2,size::<bool>()),(1,size::<u32>()),
        (1,size::<Result<()>>()),(2,size::<&[u32]>()),(1,size::<core::ops::RangeTo<usize>>()),
        (1,size::<Option<&[u32]>>()),(2,size::<Result<NaturalRef<'_>>>()),
        (1,size::<NaturalRef<'_>>()),(1,size::<&NaturalRef<'_>>()),(1,size::<Error>())], children)
}
pub(super) const fn add(children: &[Option<u64>;5]) -> Option<u64> {
    frame(&[(2,size::<&NaturalRef<'_>>()),(3,size::<&mut [u32]>()),(1,size::<&NaturalCapacity>()),
        (1,size::<CancellationToken<'_>>()),(1,size::<Result<()>>()),(3,size::<&[u32]>()),
        (1,size::<Result<u64>>()),(2,size::<u64>()),(2,size::<usize>()),
        (2,size::<&mut usize>()),(1,size::<&mut u64>()),(1,size::<Result<bool>>()),(1,size::<bool>()),
        (2,size::<Result<NaturalRef<'_>>>()),(1,size::<NaturalRef<'_>>()),(1,size::<Error>())], children)
}
