//! 对应任务§9.1～9.2的完整参数、保留局部、返回与传播错误。

use cosmos_foundation::{CancellationToken, Error, Result};
use crate::{Domain, Position, RelationView};
use crate::u64_cost::{leaves::Leaves, source::SourceCosts};

pub(super) struct RelationCosts {
    #[cfg(test)] pub offsets_step: u64,
    #[cfg(test)] pub targets_step: u64,
    pub check: u64,
    #[cfg(test)] pub row_bounds: u64,
    pub len: u64, pub target_count: u64, pub target_at: u64,
    pub check_domains: u64, pub total_target_count: u64,
}

/// 仅在泛型 inline const 中求值；所有非主导子项亦先受检，不以 max 吞 None。
pub(super) const fn compute<S, T>(
    leaf: &Leaves, source: &SourceCosts, target: &SourceCosts, slice_len: u64,
) -> Option<RelationCosts> {
    let offsets_step = total!(bytes!(&[u64]),bytes!(u64),bytes!(&mut usize),bytes!(&mut u64),
        bytes!(CancellationToken<'_>),copies!(5,usize),copies!(2,u64),bytes!(Result<()>),
        bytes!(Result<u64>),copies!(3,bool),bytes!(Result<bool>),bytes!(Error),
        largest!(leaf.observe,slice_len,leaf.read,leaf.error));
    let targets_step = total!(bytes!(&[u64]),bytes!(u64),bytes!(&mut usize),
        bytes!(CancellationToken<'_>),copies!(5,usize),bytes!(u64),bytes!(Result<()>),
        bytes!(Result<u64>),copies!(3,bool),bytes!(Result<bool>),bytes!(Error),
        largest!(leaf.observe,slice_len,leaf.read,leaf.error));
    let check = total!(bytes!(&Domain<S>),bytes!(&Domain<T>),copies!(2,&[u64]),
        bytes!(CancellationToken<'_>),copies!(7,u64),copies!(6,usize),bytes!(Result<()>),
        copies!(3,Result<u64>),bytes!(Result<usize>),bytes!(Result<bool>),copies!(3,bool),
        bytes!(RelationView<'_,'_,'_,'_,S,T>),bytes!(Result<RelationView<'_,'_,'_,'_,S,T>>),
        bytes!(Error),largest!(leaf.observe,source.domain_len,target.domain_len,leaf.count,
            leaf.to_usize,leaf.to_u64,slice_len,leaf.read,offsets_step,targets_step,leaf.error));
    let row_bounds = total!(bytes!(&RelationView<'_,'_,'_,'_,S,T>),bytes!(Position<'_,S>),
        copies!(3,u64),copies!(2,usize),copies!(2,Result<u64>),bytes!(Result<usize>),
        bytes!((u64,u64)),bytes!(Result<(u64,u64)>),bytes!(Error),
        largest!(source.domain_resolve,leaf.to_usize,leaf.read));
    let len = total!(bytes!(&RelationView<'_,'_,'_,'_,S,T>),bytes!(u64),source.domain_len);
    let target_count = total!(bytes!(&RelationView<'_,'_,'_,'_,S,T>),bytes!(Position<'_,S>),
        bytes!(Result<(u64,u64)>),bytes!((u64,u64)),copies!(3,u64),bytes!(Result<u64>),
        bytes!(Error),row_bounds);
    let target_at = total!(bytes!(&RelationView<'_,'_,'_,'_,S,T>),bytes!(Position<'_,S>),bytes!(u64),
        bytes!(Result<(u64,u64)>),bytes!((u64,u64)),copies!(5,u64),bytes!(usize),
        bytes!(Result<usize>),bytes!(Result<u64>),bytes!(bool),bytes!(Result<Position<'_,T>>),
        bytes!(Error),largest!(row_bounds,leaf.to_usize,leaf.read,target.domain_position,leaf.error));
    let check_domains = take_cost!(super::read::binding::<S,T>(leaf.error));
    let total_target_count = take_cost!(super::read::total::<S,T>(slice_len,leaf.to_u64));
    Some(RelationCosts {
        #[cfg(test)] offsets_step,
        #[cfg(test)] targets_step,
        check,
        #[cfg(test)] row_bounds,
        len,target_count,target_at,check_domains,total_target_count,
    })
}
