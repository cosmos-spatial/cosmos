//! 规范构造的完整保留量，空分支不豁免非空必需来源。

use cosmos_foundation::{CancellationToken, Error, Result};
use crate::NaturalRef;
use super::arithmetic::{frame, size};

pub(super) const fn construct(children: &[Option<u64>; 7]) -> Option<u64> {
    frame(&[(1,size::<&[u32]>()),(1,size::<CancellationToken<'_>>()),
        (2,size::<usize>()),(2,size::<bool>()),(1,size::<Result<()>>()),
        (1,size::<Result<u32>>()),(3,size::<u32>()),(4,size::<u64>()),
        (3,size::<Option<u64>>()),(1,size::<NaturalRef<'_>>()),
        (1,size::<Result<NaturalRef<'_>>>()),(1,size::<Error>())], children)
}
