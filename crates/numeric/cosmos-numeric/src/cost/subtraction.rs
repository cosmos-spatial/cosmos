//! 减法五父完整槽；循环及互斥分支共用槽，不按ABI或优化减计。

use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken, Error, Result};
use crate::{NaturalRef, NaturalCapacity};
use super::arithmetic::{frame, size};

pub(super) const fn plan(children: &[Option<u64>;2]) -> Option<u64> {
    frame(&[(1,size::<&NaturalRef<'_>>()),(1,size::<u64>()),
        (2,size::<Result<NaturalCapacity>>()),(1,size::<NaturalCapacity>()),(1,size::<Error>())], children)
}
pub(super) const fn preflight(children: &[Option<u64>;5]) -> Option<u64> {
    frame(&[(1,size::<&NaturalRef<'_>>()),(1,size::<&[u32]>()),(1,size::<&NaturalCapacity>()),
        (2,size::<u64>()),(2,size::<usize>()),(2,size::<bool>()),(1,size::<Result<u64>>()),(1,size::<Error>())], children)
}
pub(super) const fn step(children: &[Option<u64>;5]) -> Option<u64> {
    frame(&[(2,size::<&[u32]>()),(2,size::<&mut [u32]>()),(2,size::<&mut usize>()),
        (1,size::<&mut u64>()),(1,size::<CancellationToken<'_>>()),(2,size::<Result<()>>()),
        (8,size::<usize>()),(10,size::<bool>()),(2,size::<Result<u32>>()),(3,size::<u32>()),
        (7,size::<u64>()),(1,size::<Result<bool>>()),(1,size::<Error>())], children)
}
pub(super) const fn finish(children: &[Option<u64>;4]) -> Option<u64> {
    frame(&[(1,size::<&mut [u32]>()),(2,size::<usize>()),(3,size::<u64>()),
        (1,size::<CancellationToken<'_>>()),(3,size::<bool>()),(2,size::<&[u32]>()),
        (1,size::<core::ops::RangeTo<usize>>()),(1,size::<Option<&[u32]>>()),
        (2,size::<Result<NaturalRef<'_>>>()),(1,size::<NaturalRef<'_>>()),
        (1,size::<&NaturalRef<'_>>()),(1,size::<Error>())], children)
}
pub(super) const fn sub(children: &[Option<u64>;7]) -> Option<u64> {
    frame(&[(2,size::<&NaturalRef<'_>>()),(3,size::<&mut [u32]>()),(1,size::<&NaturalCapacity>()),
        (1,size::<CancellationToken<'_>>()),(1,size::<Result<()>>()),(3,size::<&[u32]>()),
        (1,size::<Result<u64>>()),(2,size::<u64>()),(2,size::<usize>()),
        (2,size::<&mut usize>()),(1,size::<&mut u64>()),(1,size::<Result<Ordering>>()),
        (1,size::<Ordering>()),(1,size::<Result<bool>>()),(1,size::<bool>()),
        (2,size::<Result<NaturalRef<'_>>>()),(1,size::<NaturalRef<'_>>()),(1,size::<Error>())], children)
}
