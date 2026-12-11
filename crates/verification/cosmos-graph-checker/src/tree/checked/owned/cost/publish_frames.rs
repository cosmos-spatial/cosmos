//! 发布与共享完整模式/目标槽。
use cosmos_foundation::{CancellationToken as T,Error,Result as R};
use cosmos_index::U64KeySource as Src;
use cosmos_memory::{Frozen,SharedBuffer as SB};
use cosmos_runtime::{BudgetedBuffer,PreparedResult as RP};
use super::super::{CheckedOwnedSourceTree as C,PreparedOwnedSourceTree as P,OwnedSourceTreeResult as G};
use super::arithmetic::{size as s,sum};
type F<'l>=BudgetedBuffer<'l,u64,Frozen>;
type PR<'s,'i,'l,K>=core::result::Result<P<'l,K>,(Error,C<'s,'i,'l,K>)>;
type RPR<'l>=core::result::Result<RP<'l,u64>,(Error,F<'l>)>;
type RFR<'l>=core::result::Result<SB<u64>,(Error,RP<'l,u64>)>;
type GFR<'l,K>=core::result::Result<G<K>,(Error,P<'l,K>)>;
type M<K>=core::marker::PhantomData<fn(K)->K>;
pub(super) const fn prepare<K>() -> Option<u64> {
    sum(&[(2,s::<C<'_,'_,'_,K>>()),(1,s::<&Src<'_,K>>()),(2,s::<*const Src<'_,K>>()),(1,s::<bool>()),(4,s::<Error>()),(2,s::<(Error,C<'_,'_,'_,K>)>()),(1,s::<&Src<'_,K>>()),(2,s::<F<'_>>()),(1,s::<RPR<'_>>()),(1,s::<RP<'_,u64>>()),(1,s::<M<K>>()),(1,s::<P<'_,K>>()),(1,s::<(Error,F<'_>)>()),(1,s::<PR<'_,'_,'_,K>>())])
}
pub(super) const fn finish<K>() -> Option<u64> {
    sum(&[(2,s::<P<'_,K>>()),(1,s::<T<'_>>()),(1,s::<R<()>>()),(4,s::<Error>()),(2,s::<(Error,P<'_,K>)>()),(2,s::<RP<'_,u64>>()),(1,s::<M<K>>()),(1,s::<RFR<'_>>()),(1,s::<SB<u64>>()),(1,s::<G<K>>()),(1,s::<(Error,RP<'_,u64>)>()),(1,s::<GFR<'_,K>>())])
}
pub(super) const fn share<K>() -> Option<u64> {
    sum(&[(1,s::<&G<K>>()),(1,s::<&SB<u64>>()),(1,s::<R<SB<u64>>>()),(1,s::<SB<u64>>()),(1,s::<M<K>>()),(1,s::<G<K>>()),(1,s::<R<G<K>>>()),(2,s::<Error>())])
}
pub(super) const fn drop_checked<K>() -> Option<u64> {
    sum(&[(1,s::<C<'_,'_,'_,K>>()),(1,s::<()>())])
}
pub(super) const fn drop_prepared<K>() -> Option<u64> {
    sum(&[(1,s::<P<'_,K>>()),(1,s::<()>())])
}
pub(super) const fn drop_result<K>() -> Option<u64> {
    sum(&[(1,s::<G<K>>()),(1,s::<()>())])
}
