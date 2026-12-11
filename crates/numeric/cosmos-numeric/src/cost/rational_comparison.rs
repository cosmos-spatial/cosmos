//! 四比较父的完整参数、局部、聚合及返回；不按词法结束抵扣。
use super::arithmetic::{frame, size};
use crate::{IntegerRef, IntegerSign, NaturalCapacity, NaturalRef, RationalRef};
use cosmos_foundation::{CancellationToken, Error, Result};
use core::cmp::Ordering;
type Capacities = (NaturalCapacity, NaturalCapacity);
pub(super) const fn plan(children: &[Option<u64>]) -> Option<u64> {
    frame(&[(2,size::<&RationalRef<'_, '_>>()),(2,size::<&IntegerRef<'_>>()),(4,size::<&NaturalRef<'_>>()),
        (2,size::<Result<NaturalCapacity>>()),(2,size::<NaturalCapacity>()),
        (1,size::<Capacities>()),(1,size::<Result<Capacities>>()),(1,size::<Error>())], children)
}
pub(super) const fn check(children: &[Option<u64>]) -> Option<u64> {
    frame(&[(2,size::<&RationalRef<'_, '_>>()),(2,size::<&[u32]>()),(2,size::<&NaturalCapacity>()),
        (2,size::<&IntegerRef<'_>>()),(4,size::<&NaturalRef<'_>>()),(2,size::<Result<(u64,usize,usize)>>()),
        (1,size::<Result<()>>()),(1,size::<Error>())], children)
}
pub(super) const fn products(children: &[Option<u64>]) -> Option<u64> {
    frame(&[(6,size::<&NaturalRef<'_>>()),(4,size::<&mut[u32]>()),(2,size::<&NaturalCapacity>()),
        (1,size::<CancellationToken<'_>>()),(2,size::<Result<NaturalRef<'_>>>()),(2,size::<NaturalRef<'_>>()),
        (2,size::<Result<Ordering>>()),(1,size::<Error>())], children)
}
pub(super) const fn compare(children: &[Option<u64>]) -> Option<u64> {
    frame(&[(2,size::<&RationalRef<'_, '_>>()),(4,size::<&mut[u32]>()),(2,size::<&NaturalCapacity>()),
        (1,size::<CancellationToken<'_>>()),(2,size::<Result<()>>()),(2,size::<&[u32]>()),
        (2,size::<&IntegerRef<'_>>()),(2,size::<IntegerSign>()),(1,size::<(IntegerSign,IntegerSign)>()),
        (4,size::<&NaturalRef<'_>>()),(2,size::<Result<Ordering>>()),(2,size::<Ordering>()),
        (1,size::<bool>()),(1,size::<Error>())], children)
}
