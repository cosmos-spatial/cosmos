//! 五个固定访问器，具名 allocation 引用独立保留。

use cosmos_memory::BufferLayout;
use crate::{NaturalRef, NaturalCapacity};
use super::arithmetic::{frame, size};

pub(super) const fn limbs() -> Option<u64> {
    frame(&[(1,size::<&NaturalRef<'_>>()),(1,size::<&[u32]>())], &[])
}
pub(super) const fn bit_len() -> Option<u64> {
    frame(&[(1,size::<&NaturalRef<'_>>()),(1,size::<u64>())], &[])
}
pub(super) const fn max_bits() -> Option<u64> {
    frame(&[(1,size::<&NaturalCapacity>()),(1,size::<u64>())], &[])
}
pub(super) const fn limb_capacity(child: Option<u64>) -> Option<u64> {
    frame(&[(1,size::<&NaturalCapacity>()),(1,size::<&BufferLayout<u32>>()),
        (1,size::<usize>())], &[child])
}
pub(super) const fn allocation_layout() -> Option<u64> {
    frame(&[(1,size::<&NaturalCapacity>()),(1,size::<BufferLayout<u32>>())], &[])
}
