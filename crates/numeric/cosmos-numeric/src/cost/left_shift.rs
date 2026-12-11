//! 左移六父完整槽；参数/局部/完整返回按定义计，不按优化或ABI省略。

use cosmos_foundation::{CancellationToken, Error, Result};
use crate::{NaturalRef, NaturalCapacity};
use super::arithmetic::{frame, size};

pub(super) const fn bits(children: &[Option<u64>;5]) -> Option<u64> {
    frame(&[(1,size::<&NaturalRef<'_>>()),(3,size::<u64>()),(1,size::<&[u32]>()),
        (1,size::<usize>()),(1,size::<bool>()),(1,size::<Option<u64>>()),
        (1,size::<Result<u64>>()),(1,size::<Error>())], children)
}
pub(super) const fn plan(children: &[Option<u64>;2]) -> Option<u64> {
    frame(&[(1,size::<&NaturalRef<'_>>()),(2,size::<u64>()),(1,size::<Result<u64>>()),
        (2,size::<Result<NaturalCapacity>>()),(1,size::<NaturalCapacity>()),(1,size::<Error>())], children)
}
pub(super) const fn preflight(children: &[Option<u64>;5]) -> Option<u64> {
    frame(&[(1,size::<&NaturalRef<'_>>()),(3,size::<u64>()),(1,size::<&[u32]>()),
        (1,size::<&NaturalCapacity>()),(2,size::<Result<u64>>()),(2,size::<usize>()),
        (2,size::<bool>()),(1,size::<Error>())], children)
}
pub(super) const fn step(children: &[Option<u64>;5]) -> Option<u64> {
    frame(&[(1,size::<&[u32]>()),(2,size::<&mut [u32]>()),(12,size::<usize>()),
        (3,size::<u32>()),(2,size::<&mut usize>()),(1,size::<&mut u64>()),
        (1,size::<CancellationToken<'_>>()),(2,size::<Result<()>>()),(15,size::<bool>()),
        (1,size::<Result<u32>>()),(7,size::<u64>()),(1,size::<Result<bool>>()),(1,size::<Error>())], children)
}
pub(super) const fn finish(children: &[Option<u64>;5]) -> Option<u64> {
    frame(&[(2,size::<&mut [u32]>()),(3,size::<usize>()),(2,size::<u32>()),(4,size::<u64>()),
        (1,size::<CancellationToken<'_>>()),(5,size::<bool>()),(1,size::<Result<()>>()),
        (2,size::<&[u32]>()),(1,size::<core::ops::RangeTo<usize>>()),(1,size::<Option<&[u32]>>()),
        (2,size::<Result<NaturalRef<'_>>>()),(1,size::<NaturalRef<'_>>()),
        (1,size::<&NaturalRef<'_>>()),(1,size::<Error>())], children)
}
pub(super) const fn shl(children: &[Option<u64>;8]) -> Option<u64> {
    frame(&[(1,size::<&NaturalRef<'_>>()),(5,size::<u64>()),(3,size::<&mut [u32]>()),
        (1,size::<&NaturalCapacity>()),(1,size::<CancellationToken<'_>>()),(1,size::<Result<()>>()),
        (2,size::<&[u32]>()),(1,size::<Result<u64>>()),(7,size::<usize>()),(1,size::<u32>()),
        (5,size::<bool>()),(1,size::<Option<usize>>()),(2,size::<&mut usize>()),
        (1,size::<&mut u64>()),(1,size::<Result<bool>>()),(2,size::<Result<NaturalRef<'_>>>()),
        (1,size::<NaturalRef<'_>>()),(1,size::<Error>())], children)
}
