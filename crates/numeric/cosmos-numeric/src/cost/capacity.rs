//! 位容量工厂的完整父槽，不复制 Memory 布局内部权威。

use cosmos_foundation::{Error, Result};
use cosmos_memory::BufferLayout;
use crate::NaturalCapacity;
use super::arithmetic::{frame, size};

pub(super) const fn capacity(children: &[Option<u64>; 3]) -> Option<u64> {
    frame(&[(2,size::<u64>()),(1,size::<bool>()),(1,size::<Option<u64>>()),
        (1,size::<Result<BufferLayout<u32>>>()),(1,size::<BufferLayout<u32>>()),
        (1,size::<NaturalCapacity>()),(1,size::<Result<NaturalCapacity>>()),
        (1,size::<Error>())], children)
}
