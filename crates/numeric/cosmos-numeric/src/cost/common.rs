//! 取消及受检读取的完整父槽，按实际函数逐项描述。

use cosmos_foundation::{CancellationToken, Error, Result};
use super::arithmetic::{frame, size};

pub(crate) const fn observe(token: Option<u64>, error: Option<u64>) -> Option<u64> {
    frame(&[(1,size::<CancellationToken<'_>>()),(1,size::<bool>()),
        (1,size::<Result<()>>()),(1,size::<Error>())], &[token,error])
}

pub(crate) const fn read(get: Option<u64>, error: Option<u64>) -> Option<u64> {
    frame(&[(1,size::<&[u32]>()),(1,size::<usize>()),(1,size::<Option<&u32>>()),
        (1,size::<u32>()),(1,size::<Result<u32>>()),(1,size::<Error>())], &[get,error])
}
