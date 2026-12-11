//! 来源、域与成功视图的真实类型尺寸及调用链。

use cosmos_foundation::{Error, Result};
use crate::{Domain, Position, SortedIndices, U64KeySource};
use super::leaves::Leaves;

pub(crate) struct SourceCosts {
    pub new: u64, pub len: u64, pub position: u64, pub resolve: u64,
    pub read: u64, pub key: u64, pub source_at: u64, pub key_at_rank: u64, pub view_len: u64,
    pub domain_new: u64, pub domain_len: u64, pub domain_position: u64, pub domain_resolve: u64,
}

pub(crate) const fn compute<K>(leaf: &Leaves) -> Option<SourceCosts> {
    let domain = take_cost!(super::domain::compute::<K>(leaf));
    let domain_new = domain.new;
    let domain_len = domain.len;
    let domain_position = domain.position;
    let domain_resolve = domain.resolve;
    let new = total!(bytes!(&[u64]),bytes!(usize),bytes!(u64),bytes!(Result<u64>),
        bytes!(Domain<K>),bytes!(U64KeySource<'_,K>),bytes!(Result<U64KeySource<'_,K>>),
        bytes!(Error),largest!(leaf.to_u64,domain_new));
    let len = total!(bytes!(&U64KeySource<'_,K>),bytes!(u64),domain_len);
    let position = total!(bytes!(&U64KeySource<'_,K>),bytes!(u64),
        bytes!(Result<Position<'_,K>>),bytes!(Error),domain_position);
    let resolve = total!(bytes!(&U64KeySource<'_,K>),bytes!(Position<'_,K>),
        bytes!(Result<u64>),bytes!(Error),domain_resolve);
    let key = total!(bytes!(&U64KeySource<'_,K>),bytes!(u64),bytes!(usize),bytes!(&[u64]),
        bytes!(Result<usize>),bytes!(Result<u64>),bytes!(Error),largest!(leaf.to_usize,leaf.read));
    let read = total!(bytes!(&U64KeySource<'_,K>),bytes!(Position<'_,K>),bytes!(u64),
        bytes!(Result<u64>),bytes!(Result<u64>),bytes!(Error),largest!(resolve,key));
    let source_at = total!(bytes!(&SortedIndices<'_,'_,'_,K>),bytes!(u64),bytes!(usize),bytes!(u64),
        bytes!(Result<usize>),bytes!(Result<u64>),bytes!(Result<Position<'_,K>>),
        bytes!(Error),largest!(leaf.to_usize,leaf.read,position));
    let key_at_rank = total!(bytes!(&SortedIndices<'_,'_,'_,K>),bytes!(usize),bytes!(u64),
        bytes!(Result<u64>),bytes!(Result<u64>),bytes!(Error),largest!(leaf.read,key));
    let view_len = total!(bytes!(&SortedIndices<'_,'_,'_,K>),bytes!(u64),len);
    Some(SourceCosts { new,len,position,resolve,read,key,source_at,key_at_rank,view_len,
        domain_new,domain_len,domain_position,domain_resolve })
}
