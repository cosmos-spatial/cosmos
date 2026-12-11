//! 完整规范化参数、局部、聚合与返回槽；不按词法存活抵扣。
use super::arithmetic::{frame, size};
use crate::{IntegerRef, IntegerSign, NaturalCapacity, NaturalRef, RationalRef};
use cosmos_foundation::{CancellationToken, Error, Result};
type Bits = (u64, u64, u64, u64);
type Capacities = (
    NaturalCapacity,
    NaturalCapacity,
    NaturalCapacity,
    NaturalCapacity,
);
type Pair<'q, 'r> = (NaturalRef<'q>, NaturalRef<'r>);
pub(super) const fn numerator(children: &[Option<u64>]) -> Option<u64> {
    frame(
        &[
            (1, size::<&RationalRef<'_, '_>>()),
            (1, size::<&IntegerRef<'_>>()),
        ],
        children,
    )
}
pub(super) const fn denominator(children: &[Option<u64>]) -> Option<u64> {
    frame(
        &[
            (1, size::<&RationalRef<'_, '_>>()),
            (1, size::<&NaturalRef<'_>>()),
        ],
        children,
    )
}
pub(super) const fn bits(children: &[Option<u64>]) -> Option<u64> {
    frame(
        &[
            (2, size::<&IntegerRef<'_>>()),
            (1, size::<IntegerSign>()),
            (2, size::<&NaturalRef<'_>>()),
            (4, size::<u64>()),
            (2, size::<bool>()),
            (1, size::<Option<u64>>()),
            (1, size::<Bits>()),
            (1, size::<Result<Bits>>()),
            (1, size::<Error>()),
        ],
        children,
    )
}
pub(super) const fn plan(children: &[Option<u64>]) -> Option<u64> {
    frame(
        &[
            (2, size::<&IntegerRef<'_>>()),
            (1, size::<Result<Bits>>()),
            (1, size::<Bits>()),
            (4, size::<u64>()),
            (4, size::<Result<NaturalCapacity>>()),
            (4, size::<NaturalCapacity>()),
            (1, size::<Capacities>()),
            (1, size::<Result<Capacities>>()),
            (1, size::<Error>()),
        ],
        children,
    )
}
pub(super) const fn check(children: &[Option<u64>]) -> Option<u64> {
    frame(
        &[
            (2, size::<&IntegerRef<'_>>()),
            (6, size::<&[u32]>()),
            (4, size::<&NaturalCapacity>()),
            (1, size::<Result<Bits>>()),
            (1, size::<Bits>()),
            (8, size::<u64>()),
            (10, size::<usize>()),
            (10, size::<bool>()),
            (1, size::<Result<()>>()),
            (1, size::<Error>()),
        ],
        children,
    )
}
pub(super) const fn exact(children: &[Option<u64>]) -> Option<u64> {
    frame(
        &[
            (3, size::<&NaturalRef<'_>>()),
            (4, size::<&mut [u32]>()),
            (2, size::<&NaturalCapacity>()),
            (1, size::<CancellationToken<'_>>()),
            (1, size::<Result<Pair<'_, '_>>>()),
            (1, size::<Pair<'_, '_>>()),
            (2, size::<NaturalRef<'_>>()),
            (1, size::<&[u32]>()),
            (1, size::<usize>()),
            (1, size::<bool>()),
            (1, size::<Result<NaturalRef<'_>>>()),
            (1, size::<Error>()),
        ],
        children,
    )
}
pub(super) const fn normalize(children: &[Option<u64>]) -> Option<u64> {
    frame(
        &[
            (2, size::<&IntegerRef<'_>>()),
            (14, size::<&mut [u32]>()),
            (4, size::<&NaturalCapacity>()),
            (1, size::<CancellationToken<'_>>()),
            (2, size::<Result<()>>()),
            (3, size::<IntegerSign>()),
            (1, size::<(IntegerSign, IntegerSign)>()),
            (4, size::<&NaturalRef<'_>>()),
            // 零值常量、单位比较及三处复制入口的只读前缀实参。
            (15, size::<&[u32]>()),
            (4, size::<[u32; 1]>()),
            (2, size::<usize>()),
            (5, size::<bool>()),
            (3, size::<Result<NaturalRef<'_>>>()),
            (3, size::<NaturalRef<'_>>()),
            (1, size::<Result<IntegerRef<'_>>>()),
            (1, size::<IntegerRef<'_>>()),
            (1, size::<RationalRef<'_, '_>>()),
            (1, size::<Result<RationalRef<'_, '_>>>()),
            (1, size::<Error>()),
        ],
        children,
    )
}

pub(super) const fn copy_normalized(children: &[Option<u64>]) -> Option<u64> {
    frame(
        &[
            (4, size::<&[u32]>()),
            (4, size::<&mut [u32]>()),
            (2, size::<&NaturalCapacity>()),
            (2, size::<u64>()),
            (1, size::<IntegerSign>()),
            (1, size::<CancellationToken<'_>>()),
            (2, size::<Result<usize>>()),
            (2, size::<usize>()),
            (2, size::<Result<NaturalRef<'_>>>()),
            (2, size::<NaturalRef<'_>>()),
            (1, size::<Result<IntegerRef<'_>>>()),
            (1, size::<IntegerRef<'_>>()),
            (1, size::<RationalRef<'_, '_>>()),
            (1, size::<Result<RationalRef<'_, '_>>>()),
            (1, size::<Error>()),
        ],
        children,
    )
}
