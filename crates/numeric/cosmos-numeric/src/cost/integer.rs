//! 四个整数桥接父的完整源码对象槽；共享错误槽按互斥分支保守保留。

use core::cmp::Ordering;
use cosmos_foundation::{CancellationToken, Error, Result};
use crate::{IntegerRef, IntegerSign, NaturalRef};
use super::arithmetic::{frame, size};

pub(super) const fn sign() -> Option<u64> {
    frame(&[(1,size::<&IntegerRef<'_>>()),(1,size::<IntegerSign>())], &[])
}

pub(super) const fn magnitude() -> Option<u64> {
    frame(&[(1,size::<&IntegerRef<'_>>()),(1,size::<&NaturalRef<'_>>())], &[])
}

/// G/N/T参数；observed、magnitude_view、limbs、n、三bool、assembled，完整返回及Error。
pub(super) const fn construct(children: &[Option<u64>; 4]) -> Option<u64> {
    frame(&[(1,size::<IntegerSign>()),(1,size::<NaturalRef<'_>>()),(1,size::<CancellationToken<'_>>()),
        (1,size::<Result<()>>()),(1,size::<&NaturalRef<'_>>()),(1,size::<&[u32]>()),(1,size::<usize>()),
        (3,size::<bool>()),(1,size::<IntegerRef<'_>>()),(1,size::<Result<IntegerRef<'_>>>()),(1,size::<Error>())], children)
}

/// 两&I/T参数；observed、两G、完整signs元组、两&N、compared、magnitude_order、negative、order、返回及Error。
pub(super) const fn compare(children: &[Option<u64>; 4]) -> Option<u64> {
    frame(&[(2,size::<&IntegerRef<'_>>()),(1,size::<CancellationToken<'_>>()),(1,size::<Result<()>>()),
        (2,size::<IntegerSign>()),(1,size::<(IntegerSign,IntegerSign)>()),(2,size::<&NaturalRef<'_>>()),
        (1,size::<Result<Ordering>>()),(1,size::<Ordering>()),(1,size::<bool>()),(1,size::<Ordering>()),
        (1,size::<Result<Ordering>>()),(1,size::<Error>())], children)
}
