//! 完整外层实际公开类型；不借用旧控制费用替代owner或完整Result。

use cosmos_foundation::{CancellationToken, Error, Result};
use cosmos_index::{Domain, PermutationView, Position, U64KeySource, U64PropertyView};
use cosmos_memory::{BufferLayout, Building, LoanBuffer};
use cosmos_runtime::{BudgetedBuffer, LedgerSnapshot, ResourceLedger};

pub type Out = (Result<()>, LedgerSnapshot);

const fn size<T>() -> Option<u64> {
    let bytes = core::mem::size_of::<T>();
    if usize::BITS > 64 && bytes > u64::MAX as usize { None } else { Some(bytes as u64) }
}

/// 仅inline const使用；未知项即使乘零也传播，乘法/加法均受检。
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

pub const fn plan<K>() -> Option<u64> {
    sum(&[
        (2,size::<&[u64]>()),(1,size::<u64>()),(1,size::<CancellationToken<'_>>()),
        (1,size::<Result<U64KeySource<'_,K>>>()),(1,size::<U64KeySource<'_,K>>()),(1,size::<Domain<K>>()),
        (1,size::<Result<BufferLayout<u64>>>()),(1,size::<BufferLayout<u64>>()),
        (1,size::<Result<BufferLayout<u8>>>()),(1,size::<BufferLayout<u8>>()),
        (2,size::<usize>()),(23,size::<u64>()),(1,size::<bool>()),
        (1,size::<Option<u64>>()),(1,size::<Result<u64>>()),(2,size::<Error>()),
        (1,size::<Result<ResourceLedger>>()),(1,size::<ResourceLedger>()),
        (2,size::<Result<()>>()),(1,size::<LedgerSnapshot>()),(1,size::<Out>()),(1,size::<Result<Out>>()),
    ])
}

pub const fn run<K>() -> Option<u64> {
    sum(&[
        (1,size::<&U64KeySource<'_,K>>()),(1,size::<&Domain<K>>()),(1,size::<&[u64]>()),
        (1,size::<BufferLayout<u64>>()),(1,size::<BufferLayout<u8>>()),(1,size::<&ResourceLedger>()),
        (1,size::<CancellationToken<'_>>()),
        (2,size::<BudgetedBuffer<'_,u64,Building>>()),(1,size::<BudgetedBuffer<'_,u8,Building>>()),
        (1,size::<Result<BudgetedBuffer<'_,u64,Building>>>()),(1,size::<Result<BudgetedBuffer<'_,u8,Building>>>()),
        (2,size::<LoanBuffer<'_,u64>>()),(1,size::<LoanBuffer<'_,u8>>()),
        (2,size::<U64PropertyView<'_,'_,K>>()),(1,size::<Result<U64PropertyView<'_,'_,K>>>()),
        (1,size::<PermutationView<'_,'_,'_,'_,K>>()),(1,size::<Result<PermutationView<'_,'_,'_,'_,K>>>()),
        (2,size::<u64>()),(1,size::<bool>()),(1,size::<Result<Position<'_,K>>>()),
        (1,size::<Position<'_,K>>()),(1,size::<Result<u64>>()),(1,size::<Result<()>>()),(1,size::<Error>()),
    ])
}

pub const fn outer<K>() -> Option<u64> { sum(&[(1,plan::<K>()),(1,run::<K>())]) }
