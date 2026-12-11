//! C_outer 只核公开实际类型；不复制 Runtime 私有 Book/Raw 或 E03B 公式。

use cosmos_foundation::{CancellationToken, Error, Result};
use cosmos_index::{Domain, Position, RelationView};
use cosmos_memory::{BufferLayout, LoanBuffer};
use cosmos_runtime::{LedgerSnapshot, ResourceLedger};

pub type Out = (Result<()>, LedgerSnapshot);

const fn size<T>() -> Option<u64> {
    let bytes = core::mem::size_of::<T>();
    if usize::BITS > 64 && bytes > u64::MAX as usize { None } else { Some(bytes as u64) }
}

/// 仅供 inline const；每个未知项、乘积及求和均立即传播，不跳过非主导项。
pub const fn sum(terms: &[(u64,Option<u64>)]) -> Option<u64> {
    let mut index = 0;
    let mut total = 0_u64;
    while index < terms.len() {
        let value = match terms[index].1 { Some(value) => value, None => return None };
        let term = match value.checked_mul(terms[index].0) { Some(value) => value, None => return None };
        total = match total.checked_add(term) { Some(value) => value, None => return None };
        index += 1;
    }
    Some(total)
}

pub const fn plan<S,T>() -> Option<u64> {
    sum(&[
        (2,size::<&[u64]>()),(2,size::<u64>()),(1,size::<CancellationToken<'_>>()),
        (1,size::<Domain<S>>()),(1,size::<Domain<T>>()),(1,size::<BufferLayout<u64>>()),
        (3,size::<usize>()),(17,size::<u64>()),(1,size::<Option<u64>>()),(1,size::<Result<u64>>()),
        (1,size::<Result<BufferLayout<u64>>>()),(2,size::<Error>()),(1,size::<Result<ResourceLedger>>()),
        (2,size::<Result<()>>()),(1,size::<LedgerSnapshot>()),(1,size::<Out>()),(1,size::<Result<Out>>()),
    ])
}

pub const fn run<S,T>() -> Option<u64> {
    sum(&[
        (1,size::<&Domain<S>>()),(1,size::<&Domain<T>>()),(2,size::<&[u64]>()),
        (1,size::<BufferLayout<u64>>()),(1,size::<CancellationToken<'_>>()),
        // helper 的 ledger 引用由第二 E03B 的 D 覆盖，申请完整 Result 和 owner
        // 分别由第二 M 和四 W 中的一份覆盖；这里不把同一槽再用作别的对象。
        (1,size::<LoanBuffer<'_,u64>>()),(1,size::<Result<&[u64]>>()),(1,size::<&[u64]>()),
        (1,size::<Result<RelationView<'_,'_,'_,'_,S,T>>>()),(1,size::<RelationView<'_,'_,'_,'_,S,T>>()),
        (3,size::<u64>()),(2,size::<bool>()),
        (1,size::<Result<Position<'_,S>>>()),(1,size::<Position<'_,S>>()),
        (1,size::<Result<Position<'_,T>>>()),(1,size::<Position<'_,T>>()),
        (1,size::<Result<u64>>()),(1,size::<Result<()>>()),(1,size::<Error>()),
    ])
}

pub const fn outer<S,T>() -> Option<u64> {
    sum(&[(1,plan::<S,T>()),(1,run::<S,T>())])
}
