//! 真实presence读取/步进及u8切片两叶的唯一四父来源。
use cosmos_foundation::{CancellationToken,Error,Result};
use crate::cost::arithmetic::{size as s,sum};
pub(crate) const fn presence_step() -> Option<u64> {
    sum(&[(1,s::<&[u8]>()),(1,s::<&mut usize>()),(1,s::<CancellationToken<'_>>()),(1,s::<Result<()>>()),
        (5,s::<usize>()),(4,s::<bool>()),(1,s::<Result<u8>>()),(1,s::<u8>()),(1,s::<Error>()),(1,s::<Result<bool>>())])
}
pub(crate) const fn presence_read() -> Option<u64> {
    sum(&[(1,s::<&[u8]>()),(1,s::<usize>()),(1,s::<Option<&u8>>()),(1,s::<&u8>()),
        (1,s::<u8>()),(1,s::<Error>()),(1,s::<Result<u8>>())])
}
pub(crate) const fn u8_len() -> Option<u64> { sum(&[(1,s::<&[u8]>()),(1,s::<usize>())]) }
pub(crate) const fn u8_get() -> Option<u64> { sum(&[(1,s::<&[u8]>()),(1,s::<usize>()),(1,s::<Option<&u8>>())]) }
