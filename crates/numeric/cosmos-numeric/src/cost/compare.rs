//! 单步与外层比较的完整父槽；循环槽复用，不乘 256。

use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken, Error, Result};
use crate::NaturalRef;
use super::arithmetic::{frame, size};

pub(super) const fn step(children: &[Option<u64>; 3]) -> Option<u64> {
    frame(&[(2,size::<&[u32]>()),(1,size::<&mut usize>()),(1,size::<CancellationToken<'_>>()),
        (6,size::<usize>()),(7,size::<bool>()),(2,size::<Result<u32>>()),
        (2,size::<u32>()),(1,size::<Result<()>>()),(1,size::<Ordering>()),
        (1,size::<Option<Ordering>>()),(1,size::<Result<Option<Ordering>>>()),
        (1,size::<Error>())], children)
}

pub(super) const fn compare(children: &[Option<u64>; 3]) -> Option<u64> {
    frame(&[(2,size::<&NaturalRef<'_>>()),(1,size::<CancellationToken<'_>>()),
        (2,size::<&[u32]>()),(1,size::<usize>()),(1,size::<&mut usize>()),
        (1,size::<Result<Option<Ordering>>>()),(1,size::<Option<Ordering>>()),
        (1,size::<Ordering>()),(1,size::<Result<Ordering>>()),(1,size::<Error>())], children)
}
