use cosmos_foundation::Result;
use crate::{Domain,Position,SortedIndices,U64KeySource};
use super::{Oracle,s};

pub(crate) fn populate(o: &mut Oracle) { populate_for::<u8>(o); }

/// 按实际 K 重建原独立来源图；不创建 K，也不附加 Copy/Clone 或静态寿命。
pub(crate) fn populate_for<K>(o: &mut Oracle) {
    o.frame("domain_new",&[s::<u64>()],&[],s::<Domain<K>>(),false,&[]);
    o.frame("domain_len",&[s::<&Domain<K>>()],&[],s::<u64>(),false,&[]);
    o.frame("position_new",&[s::<&Domain<K>>(),s::<u64>()],&[],s::<Position<'_,K>>(),false,&[]);
    o.frame("domain_position",&[s::<&Domain<K>>(),s::<u64>()],&[s::<bool>()],s::<Result<Position<'_,K>>>(),true,&["position_new","error"]);
    o.frame("position_source",&[s::<Position<'_,K>>()],&[],s::<&Domain<K>>(),false,&[]);
    o.frame("position_index",&[s::<Position<'_,K>>()],&[],s::<u64>(),false,&[]);
    o.frame("ptr_eq",&[s::<*const Domain<K>>(),s::<*const Domain<K>>()],&[],s::<bool>(),false,&[]);
    o.frame("domain_resolve",&[s::<&Domain<K>>(),s::<Position<'_,K>>()],&[s::<&Domain<K>>(),s::<u64>(),s::<bool>(),s::<bool>()],s::<Result<u64>>(),true,&["position_source","position_index","ptr_eq","error"]);
    o.frame("source_new",&[s::<&[u64]>()],&[s::<usize>(),s::<u64>(),s::<Result<u64>>(),s::<Domain<K>>(),s::<U64KeySource<'_,K>>()],s::<Result<U64KeySource<'_,K>>>(),true,&["to_u64","domain_new"]);
    o.frame("source_len",&[s::<&U64KeySource<'_,K>>()],&[],s::<u64>(),false,&["domain_len"]);
    o.frame("source_position",&[s::<&U64KeySource<'_,K>>(),s::<u64>()],&[],s::<Result<Position<'_,K>>>(),true,&["domain_position"]);
    o.frame("source_resolve",&[s::<&U64KeySource<'_,K>>(),s::<Position<'_,K>>()],&[],s::<Result<u64>>(),true,&["domain_resolve"]);
    o.frame("source_key",&[s::<&U64KeySource<'_,K>>(),s::<u64>()],&[s::<usize>(),s::<&[u64]>(),s::<Result<usize>>()],s::<Result<u64>>(),true,&["to_usize","read"]);
    o.frame("source_read",&[s::<&U64KeySource<'_,K>>(),s::<Position<'_,K>>()],&[s::<u64>(),s::<Result<u64>>()],s::<Result<u64>>(),true,&["source_resolve","source_key"]);
    o.frame("view_source_at",&[s::<&SortedIndices<'_,'_,'_,K>>(),s::<u64>()],&[s::<usize>(),s::<u64>(),s::<Result<usize>>(),s::<Result<u64>>()],s::<Result<Position<'_,K>>>(),true,&["to_usize","read","source_position"]);
    o.frame("view_key_at",&[s::<&SortedIndices<'_,'_,'_,K>>(),s::<usize>()],&[s::<u64>(),s::<Result<u64>>()],s::<Result<u64>>(),true,&["read","source_key"]);
    o.frame("view_len",&[s::<&SortedIndices<'_,'_,'_,K>>()],&[],s::<u64>(),false,&["source_len"]);
}
