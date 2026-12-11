//! 排列身份及旧到新读取的唯一费用公式；旧完整查询和新窄投影共用。
use cosmos_foundation::{Error, Result};
use crate::{Domain, PermutationView, Position};
use crate::u64_cost::leaves::Leaves;

pub(crate) const fn ptr_eq<K>() -> Option<u64> {
    Some(total!(copies!(2,*const Domain<K>),bytes!(bool)))
}

/// 两端对象身份均计；仅const规划，任一尺寸/加乘未知即None，O(1)。
pub(crate) const fn check_domains<K>(error: u64) -> Option<u64> {
    let pointer = take_cost!(ptr_eq::<K>());
    Some(total!(bytes!(&PermutationView<'_,'_,'_,'_,K>),copies!(2,&Domain<K>),
        bytes!(bool),bytes!(Result<()>),bytes!(Error),largest!(pointer,error)))
}

/// 对真实旧域resolve、q读取及新域position逐链计价；精确受检，O(1)。
pub(crate) const fn to_new<K>(leaf: &Leaves, domain_resolve: u64, domain_position: u64) -> Option<u64> {
    Some(total!(bytes!(&PermutationView<'_,'_,'_,'_,K>),bytes!(Position<'_,K>),copies!(2,u64),
        bytes!(usize),copies!(2,Result<u64>),bytes!(Result<usize>),bytes!(Result<Position<'_,K>>),bytes!(Error),
        largest!(domain_resolve,leaf.to_usize,leaf.read,domain_position)))
}

/// 对真实新域resolve、p读取及旧域position逐链计价；精确受检，O(1)。
pub(crate) const fn to_old<K>(leaf: &Leaves, domain_resolve: u64, domain_position: u64) -> Option<u64> {
    Some(total!(bytes!(&PermutationView<'_,'_,'_,'_,K>),bytes!(Position<'_,K>),copies!(2,u64),
        bytes!(usize),copies!(2,Result<u64>),bytes!(Result<usize>),bytes!(Result<Position<'_,K>>),bytes!(Error),
        largest!(domain_resolve,leaf.to_usize,leaf.read,domain_position)))
}
