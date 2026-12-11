//! 对应RBF05C2§6：完整参数、局部、返回、传播错误及独立父子帧。

use cosmos_foundation::{CancellationToken, Error, Result};
use cosmos_memory::LoanBuffer;
use crate::{Domain, PermutationView, Position, U64KeySource, U64PropertyView};
use crate::u64_cost::{leaves::Leaves, loan::LoanCosts, source::SourceCosts};

pub(super) struct PropertyCosts {
    pub domain: u64, pub values: u64, pub scalar: u64, pub len: u64,
    pub position: u64, pub read: u64, pub permutation: u64, pub domains: u64,
    pub step: u64, pub migrate: u64,
}

/// 旧完整排列值仅作已审子链上界；新增父帧始终独立相加。
/// 所有项先受检，即使不主导max也不吞None；只在inline const执行。
pub(super) const fn compute<K>(
    leaf: &Leaves, loan: &LoanCosts, source: &SourceCosts, permutation_bound: u64,
) -> Option<PropertyCosts> {
    let domain = total!(bytes!(&U64KeySource<'_,K>),bytes!(&Domain<K>));
    let values = total!(bytes!(&U64KeySource<'_,K>),bytes!(&[u64]));
    let scalar = total!(bytes!(&U64KeySource<'_,K>),bytes!(&Domain<K>),bytes!(&[u64]),
        copies!(2,U64PropertyView<'_,'_,K>),largest!(domain,values));
    let len = total!(bytes!(&U64PropertyView<'_,'_,K>),bytes!(u64),source.domain_len);
    let position = total!(bytes!(&U64PropertyView<'_,'_,K>),bytes!(u64),
        bytes!(Result<Position<'_,K>>),bytes!(Error),source.domain_position);
    let read = total!(bytes!(&U64PropertyView<'_,'_,K>),bytes!(Position<'_,K>),
        copies!(2,Result<u64>),bytes!(u64),bytes!(Result<usize>),bytes!(usize),bytes!(Error),
        largest!(source.domain_resolve,leaf.to_usize,leaf.read));
    let permutation = total!(bytes!(&U64PropertyView<'_,'_,K>),bytes!(&Domain<K>),bytes!(&[u64]),
        bytes!(&mut LoanBuffer<'_,u64>),bytes!(LoanBuffer<'_,u8>),bytes!(CancellationToken<'_>),
        bytes!(Result<PermutationView<'_,'_,'_,'_,K>>),bytes!(Error),permutation_bound);
    let ptr_eq = take_cost!(crate::permutation_cost::read::ptr_eq::<K>());
    let domains = take_cost!(crate::permutation_cost::read::check_domains::<K>(leaf.error));
    let step = total!(bytes!(&U64PropertyView<'_,'_,K>),bytes!(&Domain<K>),
        bytes!(&PermutationView<'_,'_,'_,'_,K>),bytes!(usize),bytes!(&mut LoanBuffer<'_,u64>),
        bytes!(CancellationToken<'_>),copies!(4,usize),copies!(2,u64),bytes!(Result<()>),
        copies!(2,Result<u64>),copies!(2,Result<Position<'_,K>>),copies!(2,Position<'_,K>),
        copies!(3,bool),bytes!(Result<bool>),bytes!(Error),
        largest!(leaf.observe,loan.len,leaf.to_u64,source.domain_position,permutation_bound,read,loan.append,leaf.error));
    let migrate = total!(bytes!(&U64PropertyView<'_,'_,K>),bytes!(&Domain<K>),
        bytes!(&PermutationView<'_,'_,'_,'_,K>),bytes!(&mut LoanBuffer<'_,u64>),bytes!(CancellationToken<'_>),
        bytes!(&Domain<K>),bytes!(u64),copies!(2,usize),bytes!(Result<()>),bytes!(Result<usize>),
        copies!(2,bool),bytes!(Result<bool>),bytes!(&[u64]),bytes!(U64PropertyView<'_,'_,K>),
        bytes!(Result<U64PropertyView<'_,'_,K>>),bytes!(Error),
        largest!(leaf.observe,domains,ptr_eq,len,leaf.to_usize,loan.capacity,loan.truncate,loan.slice,step,leaf.error));
    Some(PropertyCosts { domain,values,scalar,len,position,read,permutation,domains,step,migrate })
}
