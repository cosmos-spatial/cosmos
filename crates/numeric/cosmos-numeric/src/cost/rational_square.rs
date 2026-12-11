//! 五生产父的完整参数、局部、聚合和返回对象，不按NLL抵扣。
use super::arithmetic::{frame,size};
use crate::{IntegerRef,IntegerSign,NaturalCapacity,NaturalRef,RationalRef,SquareClassification};
use cosmos_foundation::{CancellationToken,Error,Result};
type P=(u64,u64,u64);
type CCC=(NaturalCapacity,NaturalCapacity,NaturalCapacity);
type NN<'s,'r>=(NaturalRef<'s>,NaturalRef<'r>);
pub(super) const fn bits(c:&[Option<u64>])->Option<u64> {
    frame(&[(1,size::<&RationalRef<'_,'_>>()),(1,size::<&IntegerRef<'_>>()),(2,size::<&NaturalRef<'_>>()),
        (3,size::<Result<P>>()),(3,size::<P>()),(9,size::<u64>()),(3,size::<bool>()),(1,size::<Error>())],c)
}
pub(super) const fn plan(c:&[Option<u64>])->Option<u64> {
    frame(&[(1,size::<&RationalRef<'_,'_>>()),(1,size::<Result<P>>()),(1,size::<P>()),(3,size::<u64>()),
        (3,size::<Result<NaturalCapacity>>()),(3,size::<NaturalCapacity>()),(1,size::<CCC>()),(1,size::<Result<CCC>>()),(1,size::<Error>())],c)
}
pub(super) const fn check(c:&[Option<u64>])->Option<u64> {
    frame(&[(1,size::<&RationalRef<'_,'_>>()),(3,size::<&[u32]>()),(3,size::<&NaturalCapacity>()),
        (1,size::<Result<P>>()),(1,size::<P>()),(6,size::<u64>()),(6,size::<usize>()),(6,size::<bool>()),
        (1,size::<Result<()>>()),(1,size::<Error>())],c)
}
pub(super) const fn natural(c:&[Option<u64>])->Option<u64> {
    frame(&[(2,size::<&NaturalRef<'_>>()),(6,size::<&mut[u32]>()),(3,size::<&NaturalCapacity>()),
        (1,size::<CancellationToken<'_>>()),(1,size::<Result<NN<'_,'_>>>()),(1,size::<NN<'_,'_>>()),(2,size::<NaturalRef<'_>>()),
        (1,size::<&[u32]>()),(1,size::<usize>()),(1,size::<bool>()),(1,size::<SquareClassification>()),
        (1,size::<Result<SquareClassification>>()),(1,size::<Error>())],c)
}
pub(super) const fn public(c:&[Option<u64>])->Option<u64> {
    frame(&[(1,size::<&RationalRef<'_,'_>>()),(9,size::<&mut[u32]>()),(3,size::<&NaturalCapacity>()),
        (1,size::<CancellationToken<'_>>()),(2,size::<Result<()>>()),(3,size::<&[u32]>()),
        (1,size::<&IntegerRef<'_>>()),(1,size::<IntegerSign>()),(2,size::<&NaturalRef<'_>>()),
        (3,size::<Result<SquareClassification>>()),(1,size::<SquareClassification>()),(1,size::<Error>())],c)
}
