//! 读取包装、六个标准 drop、查询和最终组合的完整父帧。
use cosmos_foundation::{Error, Result};
use cosmos_index::U64KeySource;
use cosmos_memory::{Bitmap, Building, Dirty, Frozen, LoanBuffer, OwnedBuffer, Ready};
use cosmos_runtime::BudgetedBuffer;
use super::super::CheckedSourceTree;
use super::arithmetic::{size as s, sum};

pub(super) const fn slice() -> Option<u64> {
    sum(&[(1,s::<&BudgetedBuffer<'_,u64,Frozen>>()),(1,s::<&OwnedBuffer<u64,Frozen>>()),(2,s::<&[u64]>())])
}
pub(super) const fn drops<K>() -> [Option<u64>;6] {
    [sum(&[(1,s::<BudgetedBuffer<'_,u8,Building>>()),(1,s::<()>())]),
     sum(&[(1,s::<BudgetedBuffer<'_,u64,Frozen>>()),(1,s::<()>())]),
     sum(&[(1,s::<CheckedSourceTree<'_,'_,'_,K>>()),(1,s::<()>())]),
     sum(&[(1,s::<LoanBuffer<'_,u8>>()),(1,s::<()>())]),
     sum(&[(1,s::<Bitmap<'_,Dirty>>()),(1,s::<()>())]),
     sum(&[(1,s::<Bitmap<'_,Ready>>()),(1,s::<()>())])]
}
pub(super) const fn query() -> Option<u64> {
    sum(&[(2,s::<Error>()),(3,s::<Result<u64>>()),(7,s::<u64>()),(1,s::<Option<u64>>())])
}
pub(super) const fn combine() -> Option<u64> {
    sum(&[(8,s::<u64>()),(2,s::<Error>()),(1,s::<bool>()),(1,s::<Option<u64>>()),(2,s::<Result<u64>>())])
}
pub(super) const fn pointer<K>() -> Option<u64> {
    sum(&[(2,s::<*const U64KeySource<'_,K>>()),(1,s::<bool>())])
}
