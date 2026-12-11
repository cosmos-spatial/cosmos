//! 真实for/checked_mul/checked_add的完整sum帧，不按14次循环复制整个帧。

use core::slice::Iter;
use cosmos_foundation::{Error, Result};
use super::{arithmetic::{frame,size}, leaves::Leaves};

pub(super) type Pair = (u64,u64);

pub(super) struct SumCosts {
    #[cfg(test)]
    pub into_iter: Option<u64>,
    #[cfg(test)]
    pub next: Option<u64>,
    pub total: Option<u64>,
}

/// 覆盖迭代器、next结果、模式绑定及外加操作数held_total。
/// 完整Result和传播Error均保留，两个unit槽即使尺寸为0仍列明。
/// 全部尺寸、乘加、max受检；固定项数下O(1)时间/辅助空间，具名const求值无共享状态。
pub(super) const fn compute(leaf: &Leaves) -> SumCosts {
    let into_iter = frame(&[(1,size::<&[Pair]>()),(1,size::<Iter<'_,Pair>>())],&[]);
    let next = frame(&[(1,size::<&mut Iter<'_,Pair>>()),(1,size::<Option<&Pair>>())],&[]);
    let total = frame(&[
        (1,size::<&[Pair]>()),(6,size::<u64>()),(2,size::<Iter<'_,Pair>>()),
        (1,size::<&mut Iter<'_,Pair>>()),(1,size::<Option<&Pair>>()),(2,size::<&Pair>()),
        (1,size::<Pair>()),(2,size::<Option<u64>>()),(2,size::<Result<u64>>()),
        (2,size::<()>()),(1,size::<Result<u64>>()),(1,size::<Error>()),
    ],&[into_iter,next,leaf.base_mul,leaf.base_add,leaf.ok_or_else]);
    SumCosts { #[cfg(test)] into_iter,#[cfg(test)] next,total }
}
